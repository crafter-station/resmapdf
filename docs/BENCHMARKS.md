# ResmaPDF (`resma`) Reproducible Benchmarks

All numbers below are measured on real, public, SHA-256-verified PDFs from the four open corpora in [`bentopdf-hyper-compress`](https://github.com/alam00000/bentopdf-hyper-compress) (`arxiv`, `cc` SafeDocs, `govdocs`, `ia` Internet Archive), plus adversarial scanned documents with embedded color photographs.

## 1. 200 Real Public PDFs (`257.3 MB`, `600` Resma runs)

Every file was verified against its published SHA-256 hash in `MANIFEST.csv`, compared 1:1 against published per-file rows in `RESULTS.csv` (`hyper`, `gs`, `qpdf`), and independently verified for rendering integrity with Poppler (`pdfinfo` + `pdftoppm 26.08.0`), which `resma` never uses internally.

### Summary by tier

| Engine | License | Total saved (`257.3 MB`) | Measured median saved | Measured median SSIM | Measured median SSIMULACRA2 | Measured median time | Failures | Files grown | Sampled Poppler OK |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `resma --preset lossless` | MIT | `18.35%` | `16.48%` | `1.0000` | `100.00` | `1.43 s` | `0` | `0` | `199 / 199` (`+1` signed skip) |
| `hyper:lossless` | AGPL-3.0 / Commercial | `19.94%` | `23.19%` | `1.0000` | N/A | N/A | `0` | `0` | N/A |
| `gs:lossless` | AGPL-3.0 | `14.61%` | `8.50%` | `0.9950` | N/A | N/A | `0` | `77` | N/A |
| `qpdf:lossless` | Apache-2.0 | `9.32%` | `7.50%` | `1.0000` | N/A | N/A | `0` | `2` | N/A |
| **`resma --preset balanced`** | **MIT** | **`55.32%`** | **`39.90%`** | **`1.0000`** | **`94.03`** | **`0.87 s`** | **`0`** | **`0`** | **`199 / 199` (`+1` signed skip)** |
| `hyper:q150` | AGPL-3.0 / Commercial | `59.72%` | `56.42%` | `0.9990` | N/A | N/A | `0` | `0` | N/A |
| `gs:q150` | AGPL-3.0 | `45.49%` | `31.26%` | `0.9890` | N/A | N/A | `0` | `59` | N/A |
| `resma --preset small` | MIT | `57.57%` | `42.63%` | `0.9999` | `91.94` | `0.86 s` | `0` | `0` | `199 / 199` (`+1` signed skip) |
| `hyper:q72` | AGPL-3.0 / Commercial | `65.43%` | `64.44%` | `0.9955` | N/A | N/A | `0` | `0` | N/A |
| `gs:q72` | AGPL-3.0 | `61.89%` | `46.94%` | `0.9810` | N/A | N/A | `0` | `46` | N/A |

Note: `cc-2023-2023091.pdf` contains a digital signature (`/FT /Sig`) and is left untouched by default (`exit 4` unless `--break-signatures` is explicitly passed), matching Hyper Compress's signed-PDF policy.

### Breakdown by corpus tranche (`balanced` vs `hyper:q150`)

| Tranche | Files | Input size | `resma --preset balanced` | `hyper:q150` | `resma --preset lossless` | `hyper:lossless` |
| --- | --- | --- | --- | --- | --- | --- |
| `arxiv` | `55` | `126.8 MB` | `60.06%` | `62.55%` | `19.77%` | `23.04%` |
| `cc` (SafeDocs) | `75` | `65.3 MB` | `62.30%` | `67.05%` | `19.14%` | `19.29%` |
| `govdocs` | `65` | `50.9 MB` | `42.48%` | `52.70%` | `16.05%` | `15.96%` |
| `ia` (Internet Archive) | `5` | `14.3 MB` | **`27.20%`** | `26.11%` | **`10.36%`** | `9.55%` |

### Comparison against macOS Preview / Quartz (`Reduce File Size`, 30-PDF subset)

On the 30-PDF stratified subset (`123.5 MB`):
- **Apple Preview / Quartz (`Reduce File Size`):** `13.55%` total saved, **`16 / 30` files grown (`53.3%`)**, **`1 / 30` crash (`SIGSEGV` inside `ImageIO` on `cc-2023-2023013.pdf`)**.
- **`resma --preset balanced`:** `73.23%` total saved (`65.08%` median), `0 / 30` failures, `0 / 30` files grown, `30 / 30` Poppler OK (`404` pages).

## 2. Exact Byte-Budget RDO (`--target`) & Region-Aware MRC 3-Layer + OCR (`CER_delta`)

Measured with Apple Vision (`VNRecognizeTextRequest`, accurate mode, language correction off) comparing OCR character edit distance between the uncompressed original and the compressed PDF:

| Document | Original | Compressed (`resma`) | Savings | Worst SSIM | SSIMULACRA2 | Apple Vision `CER_delta` |
| --- | --- | --- | --- | --- | --- | --- |
| `scan-with-photo.pdf` (scanned contract + embedded color photo + red stamp + blue signature) | `4.75 MB` | **`66.4 KB`** (`--target 85KB`, MRC 3-layer) | **`-98.60%`** (`71.6x`) | `0.9906` | `77.93` | **`0.0007`** (`1 / 1520` chars) |
| `mixed-6p.pdf` p1 (6-page mixed scans + photos + 1600 DPI logo) | `23.7 MB` | **`218 KB`** (`--target 250KB`, MRC + RDO) | **`-99.08%`** (`108x`) | `0.9804` | `74.61` | **`0.0007`** (`2 / 2758` chars) |
| `govdocs-005-005004.pdf` p9 (real US Gov scan, CSV row 334) | `3.54 MB` | `753 KB` (`balanced`) | `-78.75%` | `0.9791` | `72.81` | **`0.0019`** (`3 / 1542` chars) |
| `ia-Simplesabotage.pdf` p6 (1944 scanned book, CSV row 400) | `2.28 MB` | `774 KB` (`balanced`) | `-66.08%` | `0.9670` | `54.25` | separate macOS check |

## 3. Known Gaps (Honest Roadmap for v0.2)

Where `hyper:q150` currently saves more than `resma v0.1` (`59.72%` vs `55.32%` across 200 PDFs):
1. **JPEG2000 (`/JPXDecode`) images:** skipped safely in v0.1 (`cc-2023-2023029.pdf`, `1.59 MB`).
2. **Non-inverted YCCK CMYK JPEGs** without `/Decode [1 0 1 0 1 0 1 0]`: skipped safely in v0.1 rather than risking color inversion (`cc-2023-2023020.pdf`).
3. **2D Group 3 CCITT (`K > 0`) scans:** skipped safely in v0.1 (`cc-2023-2023027.pdf`).
4. **CFF / Type 1 (`/FontFile` / `/FontFile3`) font subsetting:** v0.1 subsets TrueType (`/FontFile2`) for both `/Type0` (`/CIDFontType2`) and Simple `/TrueType` (`/WinAnsiEncoding` + `/Differences`), including Microsoft Word's shared `Type0 + WinAnsi` pairs.

## 4. Reproduce It Yourself

Prerequisites: Rust, Python 3, and Poppler (`brew install poppler` / `apt install poppler-utils`). The exact 200 input filenames and SHA-256 hashes are pinned in `bench/CORPUS_200.sha256`.

```bash
cargo build --release
./target/release/resma setup
python3 bench/fetch_200.py /tmp/resma-bench/meta /tmp/resma-bench/corpus_200
RESMA_BIN=./target/release/resma python3 bench/run_200.py \
  /tmp/resma-bench/meta /tmp/resma-bench/corpus_200 /tmp/resma-bench/out_200 /tmp/resma-rerun.csv
```

Note: 1 signed PDF (`cc-2023-2023091.pdf`) is skipped untouched by default (`exit 4`), so 597 processed runs pass sampled Poppler checks (first/middle/last page) with 3 signed-file skips. Published raw rows live in `bench/RESULTS_200.csv`.
