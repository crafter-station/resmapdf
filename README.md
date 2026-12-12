# ResmaPDF (`resma`)

Local-first, agent-native PDF toolkit in Rust with deterministic transforms, exact byte-budget Rate-Distortion compression (`--target`), Region-Aware MRC 3-layer segmentation, TrueType font subsetting, and visual verification (`SSIM` + `SSIMULACRA2`).

Companion to [`hoja`](https://github.com/crafter-station/hoja): **`hoja` reads and annotates; `resma` transforms and proves.**

MIT-licensed core (zero GPL / AGPL dependencies).

## Highlights

- **Exact byte-budget compression (`--target 2MB`):** Lagrangian Rate-Distortion optimization allocates bits per image by rendered on-page area (parsed from PDF CTM `q`/`Q`/`cm`/`Do` stacks) and perceptual utility (`SSIMULACRA2`), instead of applying one blind global DPI/quality hammer.
- **Region-Aware Picture-Excluding MRC 3-Layer:** Automatically detects scanned document pages, isolates embedded continuous-tone photographs into the smooth background layer (`Bg`), and encodes razor-sharp text, borders, red stamps, and blue signatures into a 1-bit CCITT Group 4 `/ImageMask` over `/Subtype /Form` (compatible with Apple Preview, PDFium, Poppler, Chrome, and Acrobat). Achieves `70x-100x` compression on scans with `CER_delta = 0.0007` on Apple Vision OCR.
- **TrueType `/FontFile2` union subsetting + deduplication:** Handles both `/Type0` (`/CIDFontType2` via remapped `/CIDToGIDMap`) and Simple `/TrueType` (`/WinAnsiEncoding` + `/Differences` with Format-4 Unicode `cmap` reinjection), including Microsoft Word's shared `Type0 + WinAnsi` font streams, guarded fail-closed by `pdfium` text + SSIM verification.
- **Agent-first guarantees:**
  - Never overwrites inputs without `--in-place` (canonicalizes symlinks).
  - Atomic writes (`temp -> sync_all -> rename`) and byte-deterministic output (`deterministic_id`).
  - Monotonic compression (`0` files grown across `600` real-world benchmark runs).
  - Structured JSON receipts with SHA-256 hashes, exit codes (`0` ok, `1` verify failed, `2` bad input, `3` target unreachable with honest floor, `4` encrypted/signed), low-token PNG contact sheets (`resma sheet`), and embedded skills (`resma skills`).

## Quick Start

```bash
cargo build --release
./target/release/resma setup

# Inspect structure, byte breakdown, scan detection, and form fields
resma inspect contract.pdf --json

# Hit a portal upload cap with perceptual floor and JSON receipt
resma compress contract.pdf -o contract-2mb.pdf --target 2MB --receipt receipt.json

# Preset compression: lossless | high | balanced | small
resma compress report.pdf -o report-opt.pdf --preset balanced

# Low-token contact sheet for multimodal agent verification
resma sheet contract-2mb.pdf -o proof.png --cols 4 --cell-width 320

# Deterministic assertions (CI / agent exit codes)
resma verify contract-2mb.pdf --max-size 2MB --pages 12 --against contract.pdf --min-ssim 0.95

# Merge, select/reorder/rotate pages, strip metadata, images to PDF
resma merge a.pdf b.pdf -o combined.pdf
resma pages combined.pdf -o extract.pdf --select "1-3,7,-1" --rotate 90
resma strip combined.pdf -o clean.pdf
resma img2pdf page1.jpg page2.png -o bundle.pdf

# Install embedded agent skill
resma skills get core
resma skills install
```

## Benchmarks

Benchmarked across **200 SHA-256 pinned public PDFs (`257.3 MB`, `bench/CORPUS_200.sha256`)** from `arxiv`, `cc` SafeDocs, `govdocs`, and Internet Archive (`ia`), verified independently with sampled Poppler (`pdftoppm`) renders:
- **`0` failures**, **`0` files grown**, **`597 / 597` sampled Poppler checks passed** across `199` processed files x `3` presets (`1` signed PDF skipped untouched by default across all 3 presets).
- **`--preset balanced`:** `55.32%` total saved (measured median `SSIM 1.0000`, measured median `SSIMULACRA2 94.03`, `0.87 s` median/file), beating Ghostscript `q150` (`45.49%`, `59` files grown) and macOS Preview/Quartz (`13.55%`, `16/30` files grown, `1` `SIGSEGV`).
- **`--preset lossless`:** `18.35%` total saved at `SSIM = 1.0000` (vs `qpdf` `9.32%`, Ghostscript `14.61%`).

See [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) and [`bench/RESULTS_200.csv`](bench/RESULTS_200.csv) to reproduce every number.

## License

MIT. See [`LICENSE`](LICENSE) and [`THIRD_PARTY_NOTICES.txt`](THIRD_PARTY_NOTICES.txt).
