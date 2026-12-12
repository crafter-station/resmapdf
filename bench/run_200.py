#!/usr/bin/env python3
import csv
import json
import os
import statistics
import subprocess
import sys
import time
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

RESMA = os.environ.get(
    "RESMA_BIN",
    "/Users/raillyhugo/Programming/crafter-station/resmapdf/target/release/resma",
)
META_DIR = sys.argv[1] if len(sys.argv) > 1 else "/tmp/resma-bench/meta"
CORPUS_DIR = sys.argv[2] if len(sys.argv) > 2 else "/tmp/resma-bench/corpus_200"
OUT_DIR = sys.argv[3] if len(sys.argv) > 3 else "/tmp/resma-bench/out_200"
CSV_OUT = sys.argv[4] if len(sys.argv) > 4 else "/Users/raillyhugo/Programming/crafter-station/resmapdf/bench/RESULTS_200.csv"

os.makedirs(OUT_DIR, exist_ok=True)

manifest = {}
with open(os.path.join(META_DIR, "MANIFEST_OSS.csv"), newline="") as f:
    for r in csv.DictReader(f):
        manifest[r["file"]] = r

hyper_res = {}
with open(os.path.join(META_DIR, "RESULTS.csv"), newline="") as f:
    for r in csv.DictReader(f):
        hyper_res.setdefault(r["file"], {})[(r["eng"], r["tier"])] = r

sel_file = os.path.join(CORPUS_DIR, "SELECTED_200.txt")
if os.path.exists(sel_file):
    files = [l.strip() for l in open(sel_file) if l.strip()]
else:
    files = sorted(f for f in os.listdir(CORPUS_DIR) if f.endswith(".pdf"))


def poppler_check(pdf_path):
    info = subprocess.run(["pdfinfo", pdf_path], capture_output=True, text=True, timeout=15)
    if info.returncode != 0:
        return False
    pages = 1
    for line in info.stdout.splitlines():
        if line.startswith("Pages:"):
            pages = int(line.split(":")[1].strip())
    for pg in sorted(set([1, max(1, pages // 2), pages])):
        r = subprocess.run(
            ["pdftoppm", "-png", "-r", "50", "-f", str(pg), "-l", str(pg), pdf_path, f"{pdf_path}.pop"],
            capture_output=True,
            timeout=20,
        )
        if r.returncode != 0:
            return False
    # Clean poppler temp pngs
    base = os.path.basename(pdf_path) + ".pop"
    parent = os.path.dirname(pdf_path)
    for fn in os.listdir(parent):
        if fn.startswith(base):
            try:
                os.remove(os.path.join(parent, fn))
            except OSError:
                pass
    return True


def run_preset(fn, preset):
    in_path = os.path.join(CORPUS_DIR, fn)
    out_path = os.path.join(OUT_DIR, f"{preset}-{fn}")
    if os.path.exists(out_path):
        os.remove(out_path)
    in_sz = os.path.getsize(in_path)
    t0 = time.perf_counter()
    try:
        p = subprocess.run(
            [RESMA, "compress", in_path, "-o", out_path, "--preset", preset],
            capture_output=True,
            text=True,
            timeout=45,
        )
    except subprocess.TimeoutExpired:
        return {
            "file": fn,
            "preset": preset,
            "tranche": manifest.get(fn, {}).get("tranche", "?"),
            "ok": False,
            "in_bytes": in_sz,
            "out_bytes": in_sz,
            "saved_pct": 0.0,
            "ssim": 0.0,
            "s2": 0.0,
            "secs": 45.0,
            "poppler_ok": False,
            "grew": False,
            "err": "TIMEOUT_45S",
        }
    dt = time.perf_counter() - t0
    if p.returncode == 4:
        # Signed or encrypted PDFs are intentionally left unmodified by default (security invariant).
        return {
            "file": fn,
            "preset": preset,
            "tranche": manifest.get(fn, {}).get("tranche", "?"),
            "ok": True,
            "in_bytes": in_sz,
            "out_bytes": in_sz,
            "saved_pct": 0.0,
            "ssim": 1.0,
            "s2": 100.0,
            "secs": round(dt, 3),
            "poppler_ok": True,
            "grew": False,
            "mrc_pages": 0,
            "dedup": 0,
            "err": "signed_passthrough",
        }
    if p.returncode != 0:
        err = p.stderr.strip().splitlines()[-1] if p.stderr.strip() else f"exit_{p.returncode}"
        return {
            "file": fn,
            "preset": preset,
            "tranche": manifest.get(fn, {}).get("tranche", "?"),
            "ok": False,
            "in_bytes": in_sz,
            "out_bytes": in_sz,
            "saved_pct": 0.0,
            "ssim": 0.0,
            "s2": 0.0,
            "secs": round(dt, 3),
            "poppler_ok": False,
            "grew": False,
            "err": err[:100],
        }
    data = json.loads(p.stdout)
    pop_ok = poppler_check(out_path)
    return {
        "file": fn,
        "preset": preset,
        "tranche": manifest.get(fn, {}).get("tranche", "?"),
        "ok": True,
        "in_bytes": in_sz,
        "out_bytes": data["output_bytes"],
        "saved_pct": data["savings_pct"],
        "ssim": data["worst_page_ssim"],
        "s2": data["worst_page_ssimulacra2"],
        "secs": round(dt, 3),
        "poppler_ok": pop_ok,
        "grew": data["output_bytes"] > in_sz,
        "mrc_pages": data.get("mrc_pages", 0),
        "dedup": data.get("deduplicated_images", 0),
        "err": "",
    }


def summarize(label, rows, hyper_tier):
    ok_rows = [r for r in rows if r["ok"]]
    tot_in = sum(r["in_bytes"] for r in rows)
    tot_out = sum(r["out_bytes"] for r in rows)
    tot_sav = (1.0 - tot_out / tot_in) * 100.0 if tot_in else 0.0
    fails = len(rows) - len(ok_rows)
    grew = sum(1 for r in ok_rows if r["grew"])
    pop_ok = sum(1 for r in ok_rows if r["poppler_ok"])

    # Compare vs Hyper, Ghostscript, MuPDF, qpdf on exact same file set
    eng_totals = {}
    for eng, tier in [
        ("hyper", hyper_tier),
        ("gs", hyper_tier),
        ("mupdf", hyper_tier),
        ("qpdf", "lossless"),
    ]:
        e_in = e_out = e_grew = e_fail = 0
        e_meds = []
        e_ssims = []
        for r in rows:
            hr = hyper_res.get(r["file"], {}).get((eng, tier))
            if not hr:
                continue
            ins = int(hr["inSize"]) if hr["inSize"] else r["in_bytes"]
            e_in += ins
            if hr["outSize"] and hr["opens"] == "true" and hr["renderFail"] != "true":
                outs = int(hr["outSize"])
                e_out += outs
                if outs > ins:
                    e_grew += 1
                if hr["saved"]:
                    e_meds.append(float(hr["saved"]))
                if hr["ssimMin"]:
                    e_ssims.append(float(hr["ssimMin"]))
            else:
                e_fail += 1
                e_out += ins
        if e_in:
            eng_totals[f"{eng}:{tier}"] = {
                "total_saved": (1.0 - e_out / e_in) * 100.0,
                "median_saved": statistics.median(e_meds) if e_meds else 0.0,
                "median_ssim": statistics.median(e_ssims) if e_ssims else 0.0,
                "grew": e_grew,
                "fails": e_fail,
            }

    wins = losses = 0
    for r in ok_rows:
        hr = hyper_res.get(r["file"], {}).get(("hyper", hyper_tier))
        if hr and hr["saved"]:
            if r["saved_pct"] >= float(hr["saved"]) - 0.5:
                wins += 1
            else:
                losses += 1

    print(f"\n==================== {label} ({len(rows)} real PDFs, {tot_in/1e6:.1f} MB) ====================")
    print(
        f"  Resma ({label:10s}): total_saved={tot_sav:5.2f}% | median_saved={statistics.median(r['saved_pct'] for r in ok_rows):5.2f}% "
        f"| median_ssim={statistics.median(r['ssim'] for r in ok_rows):.4f} | median_S2={statistics.median(r['s2'] for r in ok_rows):.2f} "
        f"| median_t={statistics.median(r['secs'] for r in ok_rows):.2f}s | fails={fails} | grew={grew} | poppler_ok={pop_ok}/{len(rows)}"
    )
    for k, v in eng_totals.items():
        print(
            f"  {k:18s}: total_saved={v['total_saved']:5.2f}% | median_saved={v['median_saved']:5.2f}% "
            f"| median_ssim={v['median_ssim']:.4f} | fails={v['fails']} | grew={v['grew']}"
        )
    print(f"  Head-to-head vs hyper:{hyper_tier}: wins/ties={wins}, losses={losses}")

    # Per-tranche breakdown
    by_tr = defaultdict(list)
    for r in rows:
        by_tr[r["tranche"]].append(r)
    print("  By tranche:")
    for tr, trows in sorted(by_tr.items()):
        tin = sum(x["in_bytes"] for x in trows)
        tout = sum(x["out_bytes"] for x in trows)
        hin = sum(int(hyper_res[x["file"]][("hyper", hyper_tier)]["inSize"]) for x in trows if ("hyper", hyper_tier) in hyper_res.get(x["file"], {}) and hyper_res[x["file"]][("hyper", hyper_tier)]["outSize"])
        hout = sum(int(hyper_res[x["file"]][("hyper", hyper_tier)]["outSize"]) for x in trows if ("hyper", hyper_tier) in hyper_res.get(x["file"], {}) and hyper_res[x["file"]][("hyper", hyper_tier)]["outSize"])
        hsav = (1.0 - hout / hin) * 100.0 if hin else 0.0
        print(f"    {tr:8s} (n={len(trows):3d}, {tin/1e6:5.1f}MB): Resma={(1-tout/tin)*100:5.2f}% vs Hyper={hsav:5.2f}%")

    bad = [r for r in rows if not r["ok"] or not r["poppler_ok"] or r["ssim"] < 0.90]
    if bad:
        print(f"  Anomalies ({len(bad)}):")
        for b in bad[:15]:
            print(f"    {b['file']} ok={b['ok']} pop={b['poppler_ok']} ssim={b['ssim']} s2={b['s2']} err={b['err']}")


all_rows = []
for preset, htier in [("lossless", "lossless"), ("balanced", "q150"), ("small", "q72")]:
    t0 = time.perf_counter()
    with ThreadPoolExecutor(max_workers=4) as ex:
        rows = list(ex.map(lambda fn: run_preset(fn, preset), files))
    dt = time.perf_counter() - t0
    print(f"\nCompleted {preset} on {len(rows)} files in {dt:.1f}s")
    summarize(preset, rows, htier)
    all_rows.extend(rows)

with open(CSV_OUT, "w", newline="") as f:
    w = csv.DictWriter(
        f,
        fieldnames=[
            "file", "preset", "tranche", "ok", "in_bytes", "out_bytes", "saved_pct",
            "ssim", "s2", "secs", "poppler_ok", "grew", "mrc_pages", "dedup", "err",
        ],
    )
    w.writeheader()
    for r in all_rows:
        w.writerow({k: r.get(k, "") for k in w.fieldnames})
print(f"\nSaved full results -> {CSV_OUT}")
