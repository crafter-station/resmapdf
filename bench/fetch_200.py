#!/usr/bin/env python3
import csv
import hashlib
import os
import struct
import subprocess
import sys
import urllib.parse
import urllib.request
import zlib
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

MANIFEST_URL = "https://raw.githubusercontent.com/alam00000/bentopdf-hyper-compress/main/bench/MANIFEST.csv"
RESULTS_URL = "https://raw.githubusercontent.com/alam00000/bentopdf-hyper-compress/main/bench/RESULTS.csv"


def ensure_meta(meta_dir):
    os.makedirs(meta_dir, exist_ok=True)
    m_path = os.path.join(meta_dir, "MANIFEST_OSS.csv")
    r_path = os.path.join(meta_dir, "RESULTS.csv")
    for path, url in [(m_path, MANIFEST_URL), (r_path, RESULTS_URL)]:
        if not os.path.exists(path) or os.path.getsize(path) < 1000:
            subprocess.run(["curl", "-fsSL", "-o", path, url], check=True)
    return m_path, r_path


def fetch_from_zip(zip_url, wanted_map, out_dir, limit):
    try:
        req = urllib.request.Request(zip_url, method="HEAD", headers={"User-Agent": "resma-bench/0.1"})
        with urllib.request.urlopen(req, timeout=12) as r:
            total = int(r.headers["Content-Length"])
        tail_size = min(65557, total)
        req = urllib.request.Request(
            zip_url,
            headers={"Range": f"bytes={total - tail_size}-{total - 1}", "User-Agent": "resma-bench/0.1"},
        )
        with urllib.request.urlopen(req, timeout=15) as r:
            tail = r.read()
        eocd = tail.rfind(b"PK\x05\x06")
        if eocd < 0:
            return []
        _, _, _, _, cd_size, cd_offset, _ = struct.unpack("<HHHHIIH", tail[eocd + 4 : eocd + 22])
        req = urllib.request.Request(
            zip_url,
            headers={"Range": f"bytes={cd_offset}-{cd_offset + cd_size - 1}", "User-Agent": "resma-bench/0.1"},
        )
        with urllib.request.urlopen(req, timeout=20) as r:
            cd = r.read()
    except Exception:
        return []

    entries = []
    pos = 0
    while pos + 46 <= len(cd):
        if cd[pos : pos + 4] != b"PK\x01\x02":
            break
        comp_method, _, _, _, comp_sz, uncomp_sz, fn_len, ex_len, cm_len, _, _, _, lh_off = struct.unpack(
            "<HHHIIIHHHHHII", cd[pos + 10 : pos + 46]
        )
        name = cd[pos + 46 : pos + 46 + fn_len].decode("utf-8", errors="ignore")
        base = os.path.basename(name)
        pos += 46 + fn_len + ex_len + cm_len
        if base in wanted_map:
            out_name, want_sha = wanted_map[base]
            entries.append((comp_method, comp_sz, fn_len, lh_off, out_name, want_sha))

    got = []
    for comp_method, comp_sz, fn_len, lh_off, out_name, want_sha in entries[:limit]:
        out_path = os.path.join(out_dir, out_name)
        if os.path.exists(out_path) and os.path.getsize(out_path) > 5_000:
            got.append(out_name)
            continue
        try:
            fetch_len = 30 + fn_len + 512 + comp_sz
            req = urllib.request.Request(
                zip_url,
                headers={"Range": f"bytes={lh_off}-{lh_off + fetch_len - 1}", "User-Agent": "resma-bench/0.1"},
            )
            with urllib.request.urlopen(req, timeout=20) as r:
                chunk = r.read()
            l_fn, l_ex = struct.unpack("<HH", chunk[26:30])
            raw = chunk[30 + l_fn + l_ex : 30 + l_fn + l_ex + comp_sz]
            data = raw if comp_method == 0 else zlib.decompress(raw, -15)
            if data[:5] == b"%PDF-" and hashlib.sha256(data).hexdigest() == want_sha:
                with open(out_path, "wb") as wf:
                    wf.write(data)
                got.append(out_name)
        except Exception:
            pass
    return got


def main():
    meta_dir = sys.argv[1] if len(sys.argv) > 1 else "/tmp/resma-bench/meta"
    out_dir = sys.argv[2] if len(sys.argv) > 2 else "/tmp/resma-bench/corpus_200"
    os.makedirs(out_dir, exist_ok=True)
    m_path, _ = ensure_meta(meta_dir)

    # Seed from already-cached files in /tmp/resma-bench/oss_corpus if present
    prev_dir = "/tmp/resma-bench/oss_corpus"
    if os.path.isdir(prev_dir):
        for fn in os.listdir(prev_dir):
            if fn.endswith(".pdf"):
                dst = os.path.join(out_dir, fn)
                if not os.path.exists(dst):
                    os.link(os.path.join(prev_dir, fn), dst)

    by_zip_cc = defaultdict(dict)
    by_zip_gd = defaultdict(dict)
    arxiv_rows = []
    ia_rows = []

    with open(m_path, newline="") as f:
        for r in csv.DictReader(f):
            if not r["bytes"] or not r["pages"] or r["encrypted"] != "false" or r["signed"] != "false":
                continue
            sz = int(r["bytes"])
            pages = int(r["pages"])
            tr = r["tranche"]
            if tr == "cc" and 40_000 <= sz <= 8_000_000 and 1 <= pages <= 45:
                by_zip_cc[r["origin_url"]][r["orig_name"]] = (r["file"], r["sha256"])
            elif tr == "govdocs" and 40_000 <= sz <= 8_000_000 and 1 <= pages <= 45:
                by_zip_gd[r["origin_url"]][r["orig_name"]] = (r["file"], r["sha256"])
            elif tr == "arxiv" and 150_000 <= sz <= 10_000_000 and 1 <= pages <= 40:
                arxiv_rows.append((r["file"], sz, r["sha256"], f"https://export.arxiv.org/pdf/{r['orig_name']}"))
            elif tr == "ia" and sz <= 12_000_000 and "/details/" in r["origin_url"]:
                ident = r["origin_url"].split("/details/")[-1].strip("/")
                ia_rows.append(
                    (r["file"], sz, r["sha256"], f"https://archive.org/download/{ident}/{urllib.parse.quote(r['orig_name'])}")
                )

    # Target: 75 cc + 65 govdocs + 55 arxiv + 5 ia = 200 stratified real public PDFs
    cc_got = []
    for zurl, wmap in sorted(by_zip_cc.items()):
        if len(cc_got) >= 75:
            break
        need = 75 - len(cc_got)
        cc_got.extend(fetch_from_zip(zurl, wmap, out_dir, need))
    print(f"cc fetched: {len(cc_got)}", flush=True)

    gd_got = []
    for zurl, wmap in sorted(by_zip_gd.items()):
        if len(gd_got) >= 65:
            break
        need = 65 - len(gd_got)
        gd_got.extend(fetch_from_zip(zurl, wmap, out_dir, need))
    print(f"govdocs fetched: {len(gd_got)}", flush=True)

    # Deterministically spread arXiv across file sizes (deterministic stride)
    arxiv_rows.sort(key=lambda x: x[0])
    stride = max(1, len(arxiv_rows) // 70)
    arxiv_cands = arxiv_rows[::stride][:75]

    def dl_direct(item):
        fname, sz, want_sha, url = item
        out_p = os.path.join(out_dir, fname)
        if os.path.exists(out_p) and os.path.getsize(out_p) > 20_000:
            return fname
        r = subprocess.run(
            ["curl", "-fsSL", "--max-time", "15", "-A", "resma-bench/0.1", "-o", out_p, url],
            capture_output=True,
        )
        if r.returncode == 0 and os.path.exists(out_p):
            with open(out_p, "rb") as rf:
                data = rf.read()
            if data[:5] == b"%PDF-" and hashlib.sha256(data).hexdigest() == want_sha:
                return fname
            os.remove(out_p)
        elif os.path.exists(out_p):
            os.remove(out_p)
        return None

    arxiv_got = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for res in ex.map(dl_direct, arxiv_cands):
            if res and len(arxiv_got) < 55:
                arxiv_got.append(res)
    print(f"arxiv fetched: {len(arxiv_got)}", flush=True)

    ia_got = []
    for item in sorted(ia_rows, key=lambda x: x[1])[:8]:
        res = dl_direct(item)
        if res and len(ia_got) < 6:
            ia_got.append(res)
    print(f"ia fetched: {len(ia_got)}", flush=True)

    all_selected = sorted(set(cc_got[:75] + gd_got[:65] + arxiv_got[:55] + ia_got[:6]))[:200]
    sel_path = os.path.join(out_dir, "SELECTED_200.txt")
    with open(sel_path, "w") as wf:
        for fn in all_selected:
            wf.write(fn + "\n")
    print(f"TOTAL SELECTED: {len(all_selected)} -> {sel_path}")


if __name__ == "__main__":
    main()
