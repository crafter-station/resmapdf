#!/usr/bin/env python3
"""Fetch and SHA-256-verify the exact 200 public PDFs pinned in bench/CORPUS_200.sha256."""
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

UPSTREAM_SHA = "d9536e89b23e5848c3088c699f3481228216cdc3"
MANIFEST_URL = f"https://raw.githubusercontent.com/alam00000/bentopdf-hyper-compress/{UPSTREAM_SHA}/bench/MANIFEST.csv"
MANIFEST_SHA256 = "67769ad3ca261b5db99acc59a7ef5b776dce52b0acc00969c007296fb0a2b884"
RESULTS_URL = f"https://raw.githubusercontent.com/alam00000/bentopdf-hyper-compress/{UPSTREAM_SHA}/bench/RESULTS.csv"
RESULTS_SHA256 = "9aea723ecc6777a3a15cc8c7b4eddcf6924bac2bba1f8f8312963daff1bee878"
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
PIN_FILE = os.path.join(SCRIPT_DIR, "CORPUS_200.sha256")


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


def load_pinned():
    pinned = {}
    with open(PIN_FILE, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            sha, fname = line.split(None, 1)
            pinned[fname.strip()] = sha.strip().lower()
    if len(pinned) != 200:
        raise SystemExit(f"Expected 200 entries in {PIN_FILE}, found {len(pinned)}")
    return pinned


def ensure_meta(meta_dir):
    os.makedirs(meta_dir, exist_ok=True)
    m_path = os.path.join(meta_dir, "MANIFEST_OSS.csv")
    r_path = os.path.join(meta_dir, "RESULTS.csv")
    for path, url, want_sha in [
        (m_path, MANIFEST_URL, MANIFEST_SHA256),
        (r_path, RESULTS_URL, RESULTS_SHA256),
    ]:
        if os.path.exists(path) and sha256_file(path) == want_sha:
            continue
        subprocess.run(["curl", "-fsSL", "-o", path, url], check=True)
        got_sha = sha256_file(path)
        if got_sha != want_sha:
            os.remove(path)
            raise SystemExit(f"SHA-256 mismatch for {url}: got {got_sha}, expected {want_sha}")
    return m_path, r_path


def fetch_from_zip(zip_url, wanted_map, out_dir):
    remaining = {}
    for orig_name, (out_name, want_sha) in wanted_map.items():
        out_path = os.path.join(out_dir, out_name)
        if os.path.exists(out_path):
            if sha256_file(out_path) == want_sha:
                continue
            os.remove(out_path)
        remaining[orig_name] = (out_name, want_sha)
    if not remaining:
        return

    try:
        req = urllib.request.Request(zip_url, method="HEAD", headers={"User-Agent": "resma-bench/0.1"})
        with urllib.request.urlopen(req, timeout=15) as r:
            total = int(r.headers["Content-Length"])
        tail_size = min(65557, total)
        req = urllib.request.Request(
            zip_url,
            headers={"Range": f"bytes={total - tail_size}-{total - 1}", "User-Agent": "resma-bench/0.1"},
        )
        with urllib.request.urlopen(req, timeout=20) as r:
            tail = r.read()
        eocd = tail.rfind(b"PK\x05\x06")
        if eocd < 0:
            return
        _, _, _, _, cd_size, cd_offset, _ = struct.unpack("<HHHHIIH", tail[eocd + 4 : eocd + 22])
        req = urllib.request.Request(
            zip_url,
            headers={"Range": f"bytes={cd_offset}-{cd_offset + cd_size - 1}", "User-Agent": "resma-bench/0.1"},
        )
        with urllib.request.urlopen(req, timeout=25) as r:
            cd = r.read()
    except Exception as exc:
        print(f"zip index fetch failed for {zip_url}: {exc}", file=sys.stderr)
        return

    pos = 0
    while pos + 46 <= len(cd):
        if cd[pos : pos + 4] != b"PK\x01\x02":
            break
        comp_method, _, _, _, comp_sz, _, fn_len, ex_len, cm_len, _, _, _, lh_off = struct.unpack(
            "<HHHIIIHHHHHII", cd[pos + 10 : pos + 46]
        )
        name = cd[pos + 46 : pos + 46 + fn_len].decode("utf-8", errors="ignore")
        base = os.path.basename(name)
        pos += 46 + fn_len + ex_len + cm_len
        if base not in remaining:
            continue
        out_name, want_sha = remaining[base]
        out_path = os.path.join(out_dir, out_name)
        try:
            fetch_len = 30 + fn_len + 512 + comp_sz
            req = urllib.request.Request(
                zip_url,
                headers={"Range": f"bytes={lh_off}-{lh_off + fetch_len - 1}", "User-Agent": "resma-bench/0.1"},
            )
            with urllib.request.urlopen(req, timeout=25) as r:
                chunk = r.read()
            l_fn, l_ex = struct.unpack("<HH", chunk[26:30])
            raw = chunk[30 + l_fn + l_ex : 30 + l_fn + l_ex + comp_sz]
            data = raw if comp_method == 0 else zlib.decompress(raw, -15)
            if data[:5] == b"%PDF-" and hashlib.sha256(data).hexdigest() == want_sha:
                with open(out_path, "wb") as wf:
                    wf.write(data)
        except Exception as exc:
            print(f"zip entry fetch failed for {out_name}: {exc}", file=sys.stderr)


def dl_direct(item, out_dir):
    fname, want_sha, url = item
    out_p = os.path.join(out_dir, fname)
    if os.path.exists(out_p):
        if sha256_file(out_p) == want_sha:
            return True
        os.remove(out_p)
    r = subprocess.run(
        ["curl", "-fsSL", "--max-time", "25", "-A", "resma-bench/0.1", "-o", out_p, url],
        capture_output=True,
    )
    if r.returncode == 0 and os.path.exists(out_p):
        if sha256_file(out_p) == want_sha:
            return True
        os.remove(out_p)
    elif os.path.exists(out_p):
        os.remove(out_p)
    return False


def main():
    meta_dir = sys.argv[1] if len(sys.argv) > 1 else "/tmp/resma-bench/meta"
    out_dir = sys.argv[2] if len(sys.argv) > 2 else "/tmp/resma-bench/corpus_200"
    os.makedirs(out_dir, exist_ok=True)

    pinned = load_pinned()
    m_path, _ = ensure_meta(meta_dir)

    by_zip = defaultdict(dict)
    direct = []
    with open(m_path, newline="") as f:
        for r in csv.DictReader(f):
            fname = r["file"]
            if fname not in pinned:
                continue
            want_sha = pinned[fname]
            tr = r["tranche"]
            if tr in ("cc", "govdocs"):
                by_zip[r["origin_url"]][r["orig_name"]] = (fname, want_sha)
            elif tr == "arxiv":
                direct.append((fname, want_sha, f"https://export.arxiv.org/pdf/{r['orig_name']}"))
            elif tr == "ia" and "/details/" in r["origin_url"]:
                ident = r["origin_url"].split("/details/")[-1].strip("/")
                url = f"https://archive.org/download/{ident}/{urllib.parse.quote(r['orig_name'])}"
                direct.append((fname, want_sha, url))

    for zurl, wmap in sorted(by_zip.items()):
        fetch_from_zip(zurl, wmap, out_dir)

    with ThreadPoolExecutor(max_workers=8) as ex:
        list(ex.map(lambda it: dl_direct(it, out_dir), direct))

    missing = []
    mismatched = []
    for fname, want_sha in sorted(pinned.items()):
        p = os.path.join(out_dir, fname)
        if not os.path.exists(p):
            missing.append(fname)
        elif sha256_file(p) != want_sha:
            mismatched.append(fname)

    if missing or mismatched:
        print(
            f"ERROR: corpus verification failed (missing={len(missing)}, mismatched={len(mismatched)})",
            file=sys.stderr,
        )
        for fn in (missing + mismatched)[:10]:
            print(f"  - {fn}", file=sys.stderr)
        sys.exit(1)

    sel_path = os.path.join(out_dir, "SELECTED_200.txt")
    with open(sel_path, "w", encoding="utf-8") as wf:
        for fn in sorted(pinned.keys()):
            wf.write(fn + "\n")
    print(f"VERIFIED 200/200 pinned SHA-256 PDFs -> {out_dir}")


if __name__ == "__main__":
    main()
