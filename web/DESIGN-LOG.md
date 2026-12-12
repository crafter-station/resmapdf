# ResmaPDF home: design log

Skill: `design-skills/skills/award-site` (SKILL.md, storytelling, taste, scroll-models, recipes, jury-checklist read in full before code).
Route: `/` in `resmapdf/web`. Run date: 2026-12-12.

## 1. The one idea

**The site IS a prepress light table: one 4.75 MB scan is pulled apart into its plates, pressed back into a 66.4 KB proof, and filed into a ream of 200 real PDFs.**

"Resma" is Spanish for a ream of paper. The brand mark is already a stack of three plates with an orange tab. The site makes that mark physical.

### Candidates (5) and the 4 killed

| # | Candidate ("the site IS a ...") | Verdict | Reason |
|---|---|---|---|
| 1 | Prepress light table where the real MRC layers separate and re-register | KEPT | The hero object (a scan that splits into a 1-bit mask plate and a background plate) belongs to resma and no other product. Every frame shows a real artifact from `public/engineering/`. |
| 2 | A paper scale that weighs files as they compress | Killed | Weight explains size but cannot show quality. SSIM and OCR proof would need a second, unrelated object. Survives only as diegetic metadata (plate weights on the bench). |
| 3 | A terminal session that types commands and prints results | Killed | hoja.crafter.run already owns "paper on a terminal's dark glass". A juror would name hoja in under 5 seconds. |
| 4 | A crash-test lab where compressors smash the same PDF | Killed | The hero would be the competitors, not resma. Crashing reads as damage, the opposite of the thesis. |
| 5 | A hydraulic press crushing a stack of paper | Killed | Crushing implies loss. The Makeables run already used a press that stamps. It also hides the layer separation that makes resma different. |

### Archetype and scroll model

- Archetype: Object hero (one sheet studied from every angle) fused with Product demo of itself (the sheet is the real output).
- Scroll model: Lenis 1.3.30 over native scroll, one GSAP 3.15.1 ticker clock (`lagSmoothing(0)`), ScrollTrigger reads Lenis. Native scroll keeps keyboard, anchors, and find-in-page. No WebGL: the plates are real rasters in CSS 3D, which keeps the first load light. Style from the constraint: a light table is flat light, which CSS renders well.
- Reduced motion: Lenis keeps running with `lerp 1`. The bench quantizes progress to its four chapter stills and crossfades between them with no travel. The ream chart jumps to its compressed end state.
- Mobile branch: same scene, lighter layout. The stage is sticky in the top 54svh, copy beats scroll below it and fade out before they reach the stage. The ream chart becomes horizontal bars. No GPU tiering needed (no canvas).

### Chapter chain (each hero carries into the next)

1. **The sheet** (light table): the real 4.75 MB scan lies on a lit table with rulers and registration marks. Hero line plus install.
2. **Separation**: the table tilts, and the same sheet lifts into two registered plates, a 24 KB 1-bit mask on clear film and a smooth background plate that keeps the photo.
3. **The proof**: the plates press back down and the 66.4 KB proof lands on top. A loupe (the cursor's job) compares input and output pixels.
4. **Real scans**: the proof is laid beside two real archive pages (GovDocs, 1944 Internet Archive) on the same table, each with a drag wipe.
5. **The ream**: those pages join 200 real PDFs. Each engine's ream starts at the 257.3 MB input height and is pressed to its real output height. Resma's ream shows its 200 real file edges from the CSV.
6. **The receipt**: the top sheet of resma's ream prints out as a receipt slip with the real receipt keys. Install and CLI live here.
7. **Finale**: the plate-stack mark becomes the giant wordmark. The macOS app waitlist sits at the visual centre below it.

### Anti-clone test (closest 3 goldenset sites)

| Site | What is close | What makes ResmaPDF different |
|---|---|---|
| oryzo | One object studied over a long scroll | Oryzo rotates a 3D coaster on a dark void. Resma separates a flat sheet into registered plates on a lit table. Ground, light and motion are all different. |
| daylight | Light, warm paper palette with photography | Daylight is lifestyle photography and serif-on-cream. Resma is prepress: rulers, registration marks, film plates, mono plate labels, ink-black frame. |
| linear | Product site with tables and a mono voice | Linear is dark UI panels. Resma's proof is physical paper reams. |
| also checked: hoja.crafter.run | Same family, paper as subject | hoja is dark terminal glass with an orange accent. Resma is light table paper with an ink frame. Different hero object (a sheet that separates vs a paper read by an agent). |

Art direction sentence no goldenset site fits: "Film plates and newsprint on a backlit prepress table, framed in press black, with one registration-orange tab."

## 2. Art direction

- Type: Schibsted Grotesk (newspaper-born grotesk) for display and body, Newsreader italic as the analog second voice, IBM Plex Mono for plate labels and metadata. The concept carries the Google fonts: they are print-room faces for a print-room site. Crafter Sans exists but is private with an undecided license, so it is not shipped here.
- Palette (from the hero object and the existing mark): press black `#121210` frame, light-table paper `#ecebe4`, lit panel `#fbfaf5`, film tint `#cfdde6`, one accent, registration orange `#f5702e`, taken from the mark's tab. Red stamp and blue ink come from the real scan.
- Chapter colour worlds: light table (1 to 4), press black (5, the ream), paper (6 and 7). Header and footer stay press black on every route so `/docs`, `/compare`, `/ai-info`, `/about` and `/engineering/mrc-rdo` share the frame.
- Motion: one easing family in `tokens.css`. Scrubbed values are namespaced `--t-*`.
- Signature moments: (1) the separation, a scrubbed 3D lift of the real mask and background plates; (2) the ream press, 200 real file edges moving from input to output position; (3) the loupe, a cursor with a job.

## 3. Scroll model, stack, assets

- `gsap@3.15.1`, `lenis@1.3.30` pinned exact, installed with `--registry https://registry.npmjs.org`. `grep -c "registry.k8s.vercel.security" bun.lock` = `0`.
- One clock: `SmoothScroll.tsx` (Lenis `raf` on `gsap.ticker`, `lagSmoothing(0)`, `lenis.on("scroll", ScrollTrigger.update)`, `window.__lenis` exposed for `seams.sh`).
- Pure timeline: `src/components/bench-timeline.ts` maps progress to plate state (`--t-tilt`, `--t-sep`, `--t-orig`, `--t-drop`, `--t-proof`, `--t-loupe`, `--t-labels`). Components only read it and write a custom property when the value changes.
- No canvas. Quality tiers are not needed. The mobile branch is a layout branch (sticky table on top, copy slides under its edge, horizontal reams).
- Assets are derived from the real files in `public/engineering/`. `orig` and `final` are cropped by their 16 px grey margin so all four layers register to the pixel (checked by compositing `mask` over `bg`). Stage plates are WebP: orig 74 KB, final 72 KB, bg 18 KB, mask 80 KB (lossless, alpha = the real 1-bit mask). The loupe uses lossless crops (`orig-hi` 454 KB, `final-hi` 237 KB) that load only after progress 0.6, so the proof the loupe shows is not recompressed.
- Ream file edges: `src/components/ream-data.ts`, generated from `bench/RESULTS_200.csv` (balanced preset, 200 rows). Totals re-derived from the CSV match the brief: balanced 55.32%, lossless 18.35%, 0 grown, 0 failed, 200/200 Poppler per preset, median 0.86 s, median SSIMULACRA2 94.59.
- Competitor figures come from the brief and the engineering post table (Hyper lossless 19.94%, qpdf grew 2/200). Hyper is shown even where it beats resma.
- First Load JS on `/`: 164 kB (shared 103 kB).

## 4. Rounds

Goldenset references for the loop: `oryzo` (object hero over a long scroll) and `daylight` (light paper palette). `darkroom`, `pangram`, `linear` also read for type and proof-chapter restraint.

Scores are Design / Usability / Creativity / Content.

| Round | Ch1 sheet | Ch2 separation | Ch3 proof + loupe | Ch4 archives | Ch5 ream | Ch6 receipt | Ch7 finale | Change (one taste variable) and biggest gap |
|---|---|---|---|---|---|---|---|---|
| 1 (1440) | 8 / 8 / 7.5 / 8 | 7.5 / 7 / 8.5 / 8 | 8 / 8 / 8.5 / 8.5 | 7.5 / 8 / 7 / 8.5 | 7 / 6.5 / 8.5 / 8.5 | 7.5 / 8 / 7.5 / 8 | 8 / 8 / 7 / 7.5 | Gap: ream labels misaligned and "saved" wrapping. The background plate tag hid behind the film. Header brand off the content edge. |
| 1 (390) | 7 / 5.5 / 7.5 / 8 | 7 / 5.5 / 8 / 8 | 7.5 / 6 / 8 / 8.5 | 7.5 / 8 / 7 / 8.5 | 7.5 / 7.5 / 8 / 8.5 | 7.5 / 8 / 7.5 / 8 | 8 / 8 / 7 / 7.5 | Layout bug, fixed outside the round budget: fading copy drifted semi-transparent over the table. |
| 2 | 8.5 / 8 / 7.5 / 8 | 8 / 8 / 8.5 / 8 | 8 / 8 / 8.5 / 8.5 | 7.5 / 8 / 7 / 8.5 | 7.5 / 7 / 8.5 / 8.5 | 7.5 / 8 / 7.5 / 8 | 8 / 8 / 7 / 7.5 | Taste change: ream label structure (value + unit rows). Layout fixes: plate tag to the bottom edge, header aligned to the beat column, phone table raised above the copy (copy slides under the table edge, no fade). Gap: ch5 heading scrolls away before the press finishes. |
| 3 | 8.5 / 8.5 / 8 / 8.5 | 8 / 8 / 8.5 / 8.5 | 8.5 / 8.5 / 8.5 / 9 | 8 / 8 / 7.5 / 8.5 | 8.5 / 8 / 8.5 / 9 | 8 / 8.5 / 7.5 / 8.5 | 7.5 / 8.5 / 7.5 / 8 | Taste change: pin ch5 on desktop (heading + reams + labels in one frame, press scrubbed across the pin). Arrival frame shows full reams, never finished. Gap: banded paper texture, "once." orphan. |
| 4 (final) | 8.5 / 8.5 / 8 / 8.5 | 8 / 8 / 8.5 / 8.5 | 8.5 / 8.5 / 8.5 / 9 | 8 / 8 / 7.5 / 8.5 | 8.5 / 8 / 8.5 / 9 | 8 / 8.5 / 7.5 / 8.5 | 8 / 8.5 / 7.5 / 8 | Craft fixes: 4 px paper-edge pattern (no sub-pixel banding), balanced finale title, real spaces between 20+ adjacent inline elements. All chapters at 7.5 or higher on every criterion. |

Weakest criterion left: Ch4 creativity (7.5). The archive pages are honest proof, but they sit as cards instead of joining the table object physically.

### Seams (permanence rule)

- 1440 and 390, 24 frames each, rounds 1 to 4. The original sheet dissolves only while the mask and background plates rise out of it, and those two plates reproduce it exactly at zero separation. The proof drops onto the plates, and the plates stay under it. The stage leaves through the top edge with the document, never by fading. The reams are never hidden. They start at input height and are pressed. The receipt feeds out of its slot. Nothing pops.
- `scrollWidth === innerWidth` at 1440 and 390.
- Reduced motion (`agent-browser set media reduced-motion`): the bench snaps between its four stills with opacity crossfades only, the ream renders pressed (`--t-press: 1`, no pin), the slip feed is off.

### Captures

- Final stills: `/tmp/resma-award-captures/r4/still-1440x900.png`, `/tmp/resma-award-captures/r4/still-390x844.png`
- Final seams: `/tmp/resma-award-captures/r4/seams-1440/contact-sheet.png`, `/tmp/resma-award-captures/r4/seams-390/contact-sheet.png` (frames `frame-00..23.png` alongside)
- Reduced motion: `/tmp/resma-award-captures/r4/reduced-strip.png`. Inner routes: `/tmp/resma-award-captures/r4/routes.png`
- Earlier rounds: `/tmp/resma-award-captures/r1`, `r2`, `r3`

## 5. SEO and prose checks (raw SSR HTML of `/`)

- Exactly one `<h1>` ("Smaller PDFs you can prove."). It is visible in SSR, and no hero text starts at `opacity: 0`.
- About 4,480 visible characters outside code blocks.
- Title is 45 characters and the description is 142. Canonical is `https://resmapdf.crafter.run`. `buildHomeGraph()` JSON-LD and `buildPageMetadata(...)` are unchanged.
- 0 glued inline text pairs. No em dashes. No `image`, `picture` or `photo` in any `alt`. Nav icons are `aria-hidden`.
- Easing audit: `cubic-bezier(` appears only in `tokens.css`, and there are no GSAP `ease:` strings.

## 5b. Adversarial juror and Round 5

Juror: GPT-6.2 Sol (different family), verdict Fix-first. Design 7.5, Usability 5.5, Creativity 8, Content 5.5. Kept: the light table, rulers, separated plates, originality.

### Resolution, defect by defect

| Juror item | Fix | Evidence |
|---|---|---|
| P2/P4/P5 exact CSV numbers | "600 / 600 Poppler renders OK" became `597 / 597` with the label "Sampled Poppler checks". The press note adds "597 sampled Poppler checks passed across 199 processed files and 3 presets. One signed PDF was skipped untouched in all 3 presets" (`cc-2023-2023091.pdf`, `signed_passthrough`, CSV rows 129/329/529). Medians are relabeled "Balanced median time / SSIM / SSIMULACRA2". GovDocs is 3.54 MB to 753 KB, -78.75% (row 334, 752,951 B). IA is 2.28 MB to 774 KB, -66.08% (row 400, 774,335 B). Each card says "Sizes are for the whole file". The IA cohort (27.20% vs Hyper 26.11%, re-derived from the 5 `ia-` rows) sits in its own dashed "Cohort total" box. The font card is 27.2% to 81.59% at SSIM 0.9995 (row 263). The receipt foot now says "Default verification samples up to 6 pages. Pass `--verify-all` to score every page." | `r5/seams-390/frame-07..10.png`, `r5/seams-1440/frame-15..18.png`, SSR grep below |
| P2 "exact byte budget" | Metadata description on `/` and in the layout changed to "ResmaPDF is an MIT Rust CLI that compresses PDFs at or below a size cap when reachable, then checks the output with SSIM and SSIMULACRA2." (137 chars). Title unchanged (45 chars). | SSR check |
| P6 mobile hero | On phones the hero (h1, lede, primary CTA, secondary CTA, full install box) sits above a shorter 46svh table in normal flow. The table becomes sticky only after the hero. | `r5/still-390x844.png` |
| P6 frame 04, proof crossing the ruler | Phone-only 3D distances (`--sep-z: 58px`, `--drop-z: 140px`), a larger rig inset, and the rig at 80% of the container. The proof lands inside the table. | `r5/seams-390/frame-03.png`, `frame-04.png` |
| P6 frame 06, blank gap | The copy lane is one flow under the table (`padding-top` = table height). Beats are 54svh, and the last beat is sized to the visible lane. | `r5/seams-390/frame-02.png`, `frame-05.png` |
| P6 frame 07, heading clipped by the table | Each copy element fades out within the last 24 px before the table edge, so no line is cut by the edge. At rest the first label sits 28 px below the edge at full opacity (unit-asserted). | `r5/seams-390/frame-04.png` ("Check it under the loupe." with a clean lane) |
| P6 frame 22, wordmark | `21vw` with 24 px side padding fits with margin on both sides. | `r5/seams-390/frame-22.png` |
| P7 keyboard loupe | A visible range under the loupe copy has `aria-label="Compare 4.75 MB input and 66.4 KB output"`. It snaps to 5 named regions (typed text, form title, portrait, red stamp, blue signature) with `aria-valuetext`, plus a visible `<output>` naming the region. Arrow keys verified. The loupe lands exactly on each region. | `r5/loupe-stops.png`, `r5/keyboard-loupe-1440.png` |
| P7 reduced motion | `flatState()` keeps tilt and separation at 0. The four stills are input, the mask plate alone on tinted film with its label, the proof, and the proof with the loupe. They crossfade by opacity only. | `r5/reduced-strip.png` (`--t-tilt: 0` at all four stops) |
| P7 contrast | `--reg-deep` changed from `#c94f12` (3.81:1) to `#9e3605` (5.89:1 on paper). `--proof-bad` changed to `#a3260f` (6.18:1). | contrast script |
| P8 install | The command shows in full on two lines at 1440 and on three lines at 390, with no hidden scroll. A "View install.sh" link to `/install.sh` sits in the box. Copy shows "Copy failed" in red when the clipboard rejects, announced via `aria-live="polite"`. The tabs use the full tablist pattern (`aria-selected`, `aria-controls`, `role="tabpanel"`, roving tabindex, Arrow/Home/End keys). The CLI examples wrap on phones. | `r5/still-1440x900.png`, `r5/still-390x844.png`, `r5/copy-failed-1440.png`, `r5/mobile-receipt.png` |
| P9 continuity and metrics | Desktop copy fades only while passing under the header, so the proof metrics stay at full contrast while on screen. A shared `PressFrame` (top ruler plus 4 registration marks) runs through Archives, the Ream (in press tint) and Receipts. | `r5/seams-1440/frame-05.png`, `frame-06.png`, `frame-09..12.png` |
| P1 waitlist errors | `!res.ok` or `ok: false` always renders the server message (or an HTTP-status fallback that says the email was not saved) in `#a3260f`, with `role="alert"`. It never shows the joined state on error. A non-JSON body is handled. Verified with a mocked 503 body that matches main's route. | `r5/waitlist-503-1440.png` |

### Round 5 scores (Design / Usability / Creativity / Content)

| Chapter | 1440 | 390 |
|---|---|---|
| Ch1 sheet | 8.5 / 8.5 / 8 / 8.5 | 8 / 8.5 / 8 / 8.5 |
| Ch2 separation | 8 / 8 / 8.5 / 8.5 | 8 / 8 / 8.5 / 8.5 |
| Ch3 proof + loupe | 8.5 / 8.5 / 8.5 / 9 | 8 / 8.5 / 8.5 / 9 |
| Ch4 archives | 8 / 8 / 7.5 / 8.5 | 8 / 8 / 7.5 / 8.5 |
| Ch5 ream | 8.5 / 8 / 8.5 / 9 | 8 / 8 / 8 / 9 |
| Ch6 receipt | 8 / 8.5 / 7.5 / 8.5 | 8 / 8.5 / 7.5 / 8.5 |
| Ch7 finale | 8 / 8.5 / 7.5 / 8 | 8 / 8.5 / 7.5 / 8 |

Usability rose most at 390, from 5.5 (juror) to 8 or higher. Content now uses CSV-exact file-level numbers with honest scope labels.

### Round 5 verification

- Timeline assertions (`bun -e` against `bench-timeline.ts`): reversible state, p=0 input, p=1 flat with the loupe, reduced stills flat with the mask on film, phone progress mapping 0 / 0.3 / 1, loupe path end, lane rest opacity 1, hero rest opacity 1. All pass.
- SSR: one `<h1>`, 5,117 visible chars, title 45, description 137, canonical intact, `buildHomeGraph()` present, 0 glued inline pairs, no em dash, no stale figures (`600 / 600`, `751 KB`, `901 KB`, `81.7%`, "exact byte budget").
- `scrollWidth === innerWidth` at 390.
- Captures: `/tmp/resma-award-captures/r5/` (`still-1440x900.png`, `still-390x844.png`, `seams-1440/contact-sheet.png`, `seams-390/contact-sheet.png`, `reduced-strip.png`, `loupe-stops.png`, `keyboard-loupe-1440.png`, `copy-failed-1440.png`, `waitlist-503-1440.png`, `mobile-receipt.png`).

### Still claiming "exact byte budget" outside my files (for main)

- `src/app/ai-info/page.tsx` line 23: "It supports exact byte-budget Rate-Distortion optimization".
- `src/app/compare/page.tsx` line 179: "exact byte-budget".

## 6. Not done (for main)

- Second adversarial juror pass on the Round 5 build (main runs it).
- `scripts/measure.mjs` (CPU 4x, wheel input), `scripts/cast.mjs` recordings, and the median of 3 Lighthouse runs were not run.
- Skill close-out (`runs/2026-12-12-resmapdf-home.md` and FRICTION entries) sits outside this task's file ownership. Proposed FRICTION entries:
  - [2026-12-12] resmapdf-home | 0 seams | Repeated: `seams.sh` montage fails on Homebrew ImageMagick (missing default font). Built the sheet with `+append/-append` instead. Second run hitting this, promotion candidate.
  - [2026-12-12] resmapdf-home | 6 mobile | Win: on phones, raising the sticky stage above the copy (copy slides under the table edge) beat fading copy over it. The fade left semi-transparent text over the hero at every intermediate frame. Proposed scroll-models rule: "sticky stage on top, copy underneath".
  - [2026-12-12] resmapdf-home | 2 assets | Win: crop the real layers to a shared registration (the page edge) and verify by compositing the mask over the background before building. Pixel-exact layers made the separation seamless with no shader.
  - [2026-12-12] resmapdf-home | 0 juror | Taste miss: the self-loop passed numbers from the brief that differed from the committed CSV (per-page vs whole-file sizes, 600 vs 597 sampled renders, unscoped medians). Proposed loop check: every figure on the page is grepped against the source CSV and labeled with its scope (file, page, cohort, preset).
  - [2026-12-12] resmapdf-home | 0 juror | Taste miss: a continuous loupe slider labeled the nearest region while showing blank paper. Proposed check: a control's label must describe what the screen shows at every value, so snap to named stops.
  - [2026-12-12] resmapdf-home | 6 craft | Missing: repeating-linear-gradient paper texture bands at sub-pixel heights when its box is scaled. Use a fixed-size `background-size` tile instead.
