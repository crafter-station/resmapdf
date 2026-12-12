---
name: resma
description: Local-first, agent-native PDF toolkit (`resma`) with deterministic transforms, target-size Rate-Distortion compression, Region-Aware MRC, and visual/OCR verification. Use when inspecting, compressing, merging, splitting, rotating, stripping, converting images to PDF, generating low-token visual contact sheets, or verifying PDF invariants locally without writing ad-hoc Python scripts.
---

# resma (ResmaPDF CLI)

`resma` is a local-first PDF write-and-verify engine designed for coding agents (`fx`, Claude Code, Codex) and developers. Every write is atomic, deterministic (`deterministic_id`), monotonic (`output <= input`), never overwrites inputs unless `--in-place` is passed, and returns a structured JSON receipt with SHA-256 hashes and perceptual verification (`SSIM` and `SSIMULACRA2`).

## Core commands

```bash
# 1. Inspect before acting (page count, byte breakdown, scan detection, fonts, form fields)
resma inspect input.pdf --json

# 2. Compress to an exact byte target (Lagrangian RDO + Region-Aware MRC + TrueType subsetting)
resma compress input.pdf -o out.pdf --target 2MB --receipt receipt.json

# 3. Compress by perceptual preset (lossless | high | balanced | small)
resma compress input.pdf -o out.pdf --preset balanced

# 4. Dry-run (predict bytes, SSIMULACRA2, and per-image codec plan without writing)
resma compress input.pdf --target 2MB --dry-run

# 5. Low-token multimodal visual proof (single PNG contact sheet)
resma sheet out.pdf -o proof.png --select 1-8 --cols 4 --cell-width 320

# 6. Verify invariants (exit 0 pass, exit 1 fail)
resma verify out.pdf --max-size 2MB --pages 12 --against input.pdf --min-ssim 0.95 --text-present "Exhibit A" --text-absent "SSN"

# 7. Merge, select/reorder/rotate pages, strip metadata, images to PDF
resma merge a.pdf b.pdf -o combined.pdf
resma pages input.pdf -o subset.pdf --select "1-3,7,-1" --rotate 90
resma strip input.pdf -o clean.pdf
resma img2pdf p1.jpg p2.png -o scan.pdf
```

## Deterministic exit codes

| Code | Meaning | Agent recovery |
| --- | --- | --- |
| `0` | Success | Parse JSON receipt from stdout |
| `1` | Verification failed (`verify` or fail-closed check) | Inspect `detail.failures` and relax target or inspect source |
| `2` | Bad input, corrupt PDF, or output aliases input | Check path/file; pass `-o` to a distinct path |
| `3` | Target byte size unreachable above perceptual floor | Read `detail.min_achievable_bytes` and either raise `--target` or lower `--min-ssimulacra2` |
| `4` | Encrypted or digitally signed PDF | Do not modify signed PDFs without explicit user approval (`--break-signatures`) |

## Pairing with `hoja`

`hoja` reads and annotates; `resma` transforms and verifies. After writing a PDF with `resma`, hand it off to `hoja ctl open out.pdf` for human review.
