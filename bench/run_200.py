#!/usr/bin/env python3
"""Run resma (lossless, balanced, small) across the pinned 200-PDF corpus and verify with Poppler."""
import csv
import hashlib
import json
import os
import shutil
import statistics
import subprocess
import sys
import time
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
REPO_ROOT = os.path.dirname(SCRIPT_DIR)
PIN_FILE = os.path.join(SCRIPT_DIR, "CORPUS_200.sha256")

RESMA = os.environ.get("RESMA_BIN", os.path.join(REPO_ROOT, "target", "release", "resma"))
META_DIR = sys.argv[1] if len(sys.argv) > 1 else "/tmp/resma-bench/meta"
CORPUS_DIR = sys.argv[2] if len(sys.argv) > 2 else "/tmp/resma-bench/corpus_200"
OUT_DIR = sys.argv[3] if len(sys.argv) > 3 else "/tmp/resma-bench/out_200"
CSV_OUT = sys.argv[4] if len(sys.argv) > 4 else "/tmp/resma-bench/RESULTS_RERUN.csv"

for tool in ("pdfinfo", "pdftoppm"):
    if not shutil.which(tool):
        raise SystemExit(f"Missing prerequisite '{tool}' (install Poppler: brew install poppler / apt install poppler-utils)")
if not os.path.isfile(RESMA):
    raise SystemExit(f"resma binary not found at {RESMA}. Build with 'cargo build --release' or set RESMA_BIN.")

os.makedirs(OUT_DIR, exist_ok=True)
os.makedirs(os.path.dirname(os.path.abspath(CSV_OUT)), exist_ok=True)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


pinned = {}
with open(PIN_FILE, encoding="utf-8") as f:
    for line in f:
        line = line.strip()
        if line:
            sha, fname = line.split(None, 1)
            pinned[fname.strip()] = sha.strip().lower()

files = sorted(pinned.keys())
for fn in files:
    p = os.path.join(CORPUS_DIR, fn)
    if not os.path.isfile(p) or sha256_file(p) != pinned[fn]:
        raise SystemExit(f"Corpus verification failed on {fn}. Run bench/fetch_200.py first.")

manifest = {}
with open(os.path.join(META_DIR, "MANIFEST_OSS.csv"), newline="") as f:
    for r in csv.DictReader(f):
        manifest[r["file"]] = r

hyper_res = {}
with open(os.path.join(META_DIR, "RESULTS.csv"), newline="") as f:
    for r in csv.DictReader(f):
        hyper_res.setdefault(r["file"], {})[(r["eng"], r["tier"])] = r


def poppler_check(pdf_path):
    """Independently render up to 3 sampled pages (first, middle, last) with Poppler."""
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
            "mrc_pages": 0,
            "dedup": 0,
            "err": "TIMEOUT_45S",
        }
    dt = time.perf_counter() - t0
    if p.returncode == 4:
        return {
            "file": fn,
            "preset": preset,
            "tranche": manifest.get(fn, {}).get("tranche", "?"),
            "ok": True,
            "in_bytes": in_sz,
            "out_bytes": in_sz,
            "saved_pct": 0.0,
            "ssim": "",
            "s2": "",
            "secs": round(dt, 3),
            "poppler_ok": "skipped",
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
            "mrc_pages": 0,
            "dedup": 0,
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
    meas_rows = [r for r in ok_rows if r["err"] != "signed_passthrough"]
    skips = sum(1 for r in ok_rows if r["err"] == "signed_passthrough")
    tot_in = sum(r["in_bytes"] for r in rows)
    tot_out = sum(r["out_bytes"] for r in rows)
    tot_sav = (1.0 - tot_out / tot_in) * 100.0 if tot_in else 0.0
    fails = len(rows) - len(ok_rows)
    grew = sum(1 for r in meas_rows if r["grew"])
    pop_ok = sum(1 for r in meas_rows if r["poppler_ok"] is True)

    print(f"\n==================== {label} ({len(rows)} real PDFs, {tot_in/1e6:.1f} MB) ====================")
    print(
        f"  Resma ({label:10s}): total_saved={tot_sav:5.2f}% | measured_median_saved={statistics.median(r['saved_pct'] for r in meas_rows):5.2f}% "
        f"| measured_median_ssim={statistics.median(r['ssim'] for r in meas_rows):.4f} "
        f"| measured_median_S2={statistics.median(r['s2'] for r in meas_rows):.2f} "
        f"| measured_median_t={statistics.median(r['secs'] for r in meas_rows):.2f}s "
        f"| fails={fails} | grew={grew} | sampled_poppler_ok={pop_ok}/{len(meas_rows)} (+{skips} signed skip)"
    )

    by_tr = defaultdict(list)
    for r in rows:
        by_tr[r["tranche"]].append(r)
    print("  By tranche:")
    for tr, trows in sorted(by_tr.items()):
        tin = sum(x["in_bytes"] for x in trows)
        tout = sum(x["out_bytes"] for x in trows)
        hin = sum(
            int(hyper_res[x["file"]][("hyper", hyper_tier)]["inSize"])
            for x in trows
            if ("hyper", hyper_tier) in hyper_res.get(x["file"], {}) and hyper_res[x["file"]][("hyper", hyper_tier)]["outSize"]
        )
        hout = sum(
            int(hyper_res[x["file"]][("hyper", hyper_tier)]["outSize"])
            for x in trows
            if ("hyper", hyper_tier) in hyper_res.get(x["file"], {}) and hyper_res[x["file"]][("hyper", hyper_tier)]["outSize"]
        )
        hsav = (1.0 - hout / hin) * 100.0 if hin else 0.0
        print(f"    {tr:8s} (n={len(trows):3d}, {tin/1e6:5.1f}MB): Resma={(1-tout/tin)*100:5.2f}% vs Hyper={hsav:5.2f}%")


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
