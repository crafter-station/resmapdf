import { ScanCompare } from "@/components/ScanCompare";
import { WaitlistForm } from "@/components/WaitlistForm";
import { REPO_URL, buildArticleGraph, buildPageMetadata } from "@/lib/seo";
import Link from "next/link";

export const metadata = buildPageMetadata({
  title: "macOS Preview made 16 of 30 test PDFs larger",
  description:
    "How we built ResmaPDF in Rust under MIT and tested it across 200 real public PDFs with zero crashes and 597 sampled Poppler checks.",
  path: "/engineering/mrc-rdo",
  type: "article",
});

export default function EngineeringMrcRdoPage() {
  const graph = buildArticleGraph({
    path: "/engineering/mrc-rdo",
    headline:
      "macOS Preview made 16 of 30 test PDFs larger, so we built an MIT Rust compressor",
    description:
      "Measurements across 200 real public PDFs, 3-layer scan compression that protects embedded portraits, shared Word font trimming, and Apple Vision OCR checks.",
    breadcrumbs: [
      { name: "Home", path: "/" },
      { name: "Engineering notes", path: "/engineering/mrc-rdo" },
    ],
  });

  return (
    <article className="essay">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />

      <header className="essay__col">
        <div className="essay__meta">
          <Link href="/">ResmaPDF</Link>
          <span>/</span>
          <span>December 12, 2026</span>
          <span>·</span>
          <span>4 min read</span>
          <span>·</span>
          <span>Railly Hugo</span>
          <span>·</span>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="essay__meta-accent"
          >
            MIT source and CSV
          </a>
        </div>

        <h1 className="essay__h1">
          macOS Preview made 16 of 30 test PDFs <em>larger</em>, so we built an
          MIT Rust compressor
        </h1>

        <p className="essay__lede">
          We ran macOS Preview&apos;s &quot;Reduce File Size&quot; filter on 30
          public PDFs (123.5 MB). Preview made 16 of them larger, saved 13.55%
          overall, and crashed inside Apple&apos;s ImageIO on{" "}
          <code>cc-2023-2023013.pdf</code>. Ghostscript made 59 of 200 test
          files larger at 150 DPI.
        </p>

        <p>
          We built ResmaPDF (<code>resma</code>), an MIT-licensed Rust CLI on
          vendored <code>qpdf</code> and <code>pdfium</code> with zero GPL or
          AGPL code. Below are the numbers from 200 public PDFs, how the engine
          works, and four bugs we caught at scale.
        </p>
      </header>

      <div className="essay__wide">
        <div className="essay__stats">
          <div className="essay__stat">
            <p className="essay__stat-val essay__stat-val--accent">16 / 30</p>
            <p className="essay__stat-lbl">
              Test PDFs enlarged by macOS Preview (plus one ImageIO crash)
            </p>
          </div>
          <div className="essay__stat">
            <p className="essay__stat-val essay__stat-val--ok">55.32%</p>
            <p className="essay__stat-lbl">
              Saved across 200 public PDFs (257.3 MB) on Resma balanced
            </p>
          </div>
          <div className="essay__stat">
            <p className="essay__stat-val">0 / 597</p>
            <p className="essay__stat-lbl">
              Failures or grown files across 597 sampled Poppler checks
            </p>
          </div>
          <div className="essay__stat">
            <p className="essay__stat-val">66.4 KB</p>
            <p className="essay__stat-lbl">
              From a 4.75 MB scan via 3-layer MRC (OCR error delta 0.0007)
            </p>
          </div>
        </div>
      </div>

      <section className="essay__section">
        <div className="essay__col">
          <p className="essay__eyebrow">01 · How typical compressors fail</p>
          <h2 className="essay__h2">One blunt DPI rule breaks real PDFs</h2>
          <p>
            Most PDF compressors apply one blunt rule. They downsample every
            image to 150 DPI and save it as JPEG at quality 75. That breaks real
            files in four ways.
          </p>
          <ul className="essay__list">
            <li>
              <strong>Wrong size per page.</strong> A 1600 px logo inside a
              1-inch header is 1600 DPI, while a 2000 px schematic across a full
              page is 235 DPI. Treating both the same wastes space on logos or
              blurs diagrams.
            </li>
            <li>
              <strong>Blind re-saving.</strong> Preview re-encodes already
              compressed JPEGs without checking whether the output is smaller.
            </li>
            <li>
              <strong>JPEG rings on text.</strong> Lossy JPEG leaves fuzzy halos
              around sharp black letters, inflating size and hurting OCR.
            </li>
            <li>
              <strong>Full embedded fonts.</strong> A four-page Word file often
              embeds 800 KB to 1.6 MB of Arial or Calibri for 52 characters.
            </li>
          </ul>
          <p>
            Resma reads the page transform stack (<code>q</code>, <code>Q</code>
            , <code>cm</code>, and <code>Do</code>) to measure each image in
            printed inches first. It then tests candidate encodings in parallel
            with <code>rayon</code> and scores each against the original using{" "}
            <code>SSIMULACRA2</code>.
          </p>
          <p>
            When you pass <code>--target 2MB</code>, Resma aims at or below that
            cap when reachable, spending bytes where they protect the most
            quality. If the quality floor blocks that target, it exits with code
            3 and reports the smallest output this run found.
          </p>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <p className="essay__eyebrow">02 · 200 real public PDFs</p>
          <h2 className="essay__h2">Measured row by row on 257.3 MB</h2>
          <p>
            We pulled 200 public PDFs (55 arXiv papers, 75 SafeDocs web files,
            65 GovDocs government scans, and 5 Internet Archive books) pinned by
            SHA-256 in <code>bench/CORPUS_200.sha256</code>. Every file matches
            the exact hashes in <code>bentopdf-hyper-compress</code> so we could
            compare row by row against Hyper Compress, Ghostscript, and qpdf.
          </p>
          <p>
            One file (<code>cc-2023-2023091.pdf</code>) has a digital signature,
            so Resma leaves it untouched (exit 4 unless you pass{" "}
            <code>--break-signatures</code>). For the other 199 files across 3
            presets (597 outputs), we rendered up to 3 sampled pages per file
            with Poppler (<code>pdftoppm 26.08.0</code>), which Resma never uses
            internally.
          </p>
        </div>

        <div className="essay__wide">
          <div className="essay__table-wrap">
            <table className="essay__table">
              <thead>
                <tr>
                  <th>Engine</th>
                  <th>License</th>
                  <th>Saved (257.3 MB)</th>
                  <th>Median saved</th>
                  <th>Median SSIM</th>
                  <th>Fails / grown</th>
                </tr>
              </thead>
              <tbody>
                <tr>
                  <td className="essay__mono">resma lossless</td>
                  <td>MIT</td>
                  <td className="essay__mono">18.35%</td>
                  <td className="essay__mono">16.48%</td>
                  <td className="essay__mono">1.0000</td>
                  <td className="essay__ok">0 / 0</td>
                </tr>
                <tr>
                  <td className="essay__mono">hyper:lossless</td>
                  <td>AGPL-3.0</td>
                  <td className="essay__mono">19.94%</td>
                  <td className="essay__mono">23.19%</td>
                  <td className="essay__mono">1.0000</td>
                  <td className="essay__mono">0 / 0</td>
                </tr>
                <tr>
                  <td className="essay__mono">gs:lossless</td>
                  <td>AGPL-3.0</td>
                  <td className="essay__mono">14.61%</td>
                  <td className="essay__mono">8.50%</td>
                  <td className="essay__mono">0.9950</td>
                  <td className="essay__bad">0 / 77</td>
                </tr>
                <tr>
                  <td className="essay__mono">qpdf:lossless</td>
                  <td>Apache-2.0</td>
                  <td className="essay__mono">9.32%</td>
                  <td className="essay__mono">7.50%</td>
                  <td className="essay__mono">1.0000</td>
                  <td className="essay__mono">0 / 2</td>
                </tr>
                <tr className="essay__row-hi">
                  <td className="essay__mono">resma balanced</td>
                  <td>MIT</td>
                  <td className="essay__ok">55.32%</td>
                  <td className="essay__mono">39.90%</td>
                  <td className="essay__mono">1.0000</td>
                  <td className="essay__ok">0 / 0</td>
                </tr>
                <tr>
                  <td className="essay__mono">hyper:q150</td>
                  <td>AGPL-3.0</td>
                  <td className="essay__mono">59.72%</td>
                  <td className="essay__mono">56.42%</td>
                  <td className="essay__mono">0.9990</td>
                  <td className="essay__mono">0 / 0</td>
                </tr>
                <tr>
                  <td className="essay__mono">gs:q150</td>
                  <td>AGPL-3.0</td>
                  <td className="essay__mono">45.49%</td>
                  <td className="essay__mono">31.26%</td>
                  <td className="essay__mono">0.9890</td>
                  <td className="essay__bad">0 / 59</td>
                </tr>
                <tr>
                  <td className="essay__mono">resma small</td>
                  <td>MIT</td>
                  <td className="essay__mono">57.57%</td>
                  <td className="essay__mono">42.63%</td>
                  <td className="essay__mono">0.9999</td>
                  <td className="essay__ok">0 / 0</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <div className="essay__col">
          <p className="essay__note">
            Resma medians cover the 199 processed files. Balanced mode took a
            median of 0.87 seconds per file and scored 94.03 on SSIMULACRA2
            (default verification samples up to 6 pages unless you pass{" "}
            <code>--verify-all</code>). Across the 5-file Internet Archive
            cohort, Resma saved 27.20% balanced versus Hyper&apos;s 26.11%. Drag
            either slider below to inspect two real public scans from the run.
          </p>
        </div>

        <div className="essay__wide">
          <div className="essay__scans">
            <ScanCompare
              before="/bench/govdocs-orig.webp"
              after="/bench/govdocs-resma.webp"
              width={932}
              height={1213}
              beforeAlt="Original GovDocs journal page with graphite fibers micrograph"
              afterAlt="Compressed GovDocs journal page from ResmaPDF balanced preset"
              file="govdocs-005-005004.pdf"
              page="page 9 · CSV row 334"
              sizeIn="3.54 MB"
              sizeOut="753 KB"
              saved="-78.75%"
              note="Whole-file sizes shown. SSIM 0.9791. Page 9 Apple Vision OCR delta 0.0019."
            />
            <ScanCompare
              before="/bench/ia-orig.webp"
              after="/bench/ia-resma.webp"
              width={932}
              height={1637}
              beforeAlt="Original 1944 Internet Archive scanned book page with DECLASSIFIED stamps"
              afterAlt="Compressed 1944 Internet Archive scanned book page from ResmaPDF balanced preset"
              file="ia-Simplesabotage.pdf"
              page="page 6 · CSV row 400"
              sizeIn="2.28 MB"
              sizeOut="774 KB"
              saved="-66.08%"
              note="Whole-file sizes shown. SSIM 0.9670. Poppler and PDFKit verified."
              cohort="All 5 Internet Archive scans together saved 27.20% on Resma versus 26.11% on Hyper q150."
            />
          </div>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <p className="essay__eyebrow">03 · 3-layer MRC scans</p>
          <h2 className="essay__h2">
            Shrinking scans 70x while keeping text sharp and portraits smooth
          </h2>
          <p>
            Enterprise tools like ABBYY and LuraTech use Mixed Raster Content
            (MRC) behind $1,000 to $10,000 yearly licenses. Instead of saving a
            scan as one large JPEG, MRC splits the page into three PDF layers.
          </p>
          <ol className="essay__list">
            <li>
              <strong>Background.</strong> Paper grain and smooth portraits sit
              in a small low-resolution JPEG.
            </li>
            <li>
              <strong>Foreground.</strong> Ink colors (black text, red stamps,
              blue signatures) sit in a tiny color layer dilated slightly past
              letter edges to prevent white halos.
            </li>
            <li>
              <strong>1-bit mask.</strong> Crisp letter outlines are stored
              losslessly at high DPI with CCITT Group 4 via the MIT{" "}
              <code>fax</code> crate.
            </li>
          </ol>
          <p>
            Resma swaps the image object in place for a standard PDF 1.4 Form
            XObject that paints the background and stamps the masked ink on top.
            The host page stream stays untouched, so Preview, Chrome, Acrobat,
            Poppler, and PDFium all render it natively.
          </p>
          <pre>
            <code>{`q 1 0 0 1 0 0 cm /Bg Do Q
q 1 0 0 1 0 0 cm /Fg Do Q   % /Fg carries /Mask -> 1-bit CCITT Group 4`}</code>
          </pre>
          <p>
            Embedded portraits are the trap. A naive black-and-white cutoff
            turns dark parts of a portrait into 1-bit ink. In{" "}
            <code>src/mrc.rs</code>, we compare 24 by 24 tiles against the
            page&apos;s paper color, group connected smooth-tone tiles into a
            bounding box with a 2-tile margin, and punch that box out of the
            1-bit mask.
          </p>
        </div>

        <div className="essay__wide">
          <div className="essay__plates">
            <figure className="essay__plate">
              <img
                src="/engineering/mrc-orig.png"
                alt="Original 4.75 MB scanned contract with color portrait, red stamp, and blue signature"
                loading="lazy"
              />
              <figcaption>
                <strong>1. Input</strong> · 4.75 MB scanned page with embedded
                color portrait, red stamp, and blue signature
              </figcaption>
            </figure>
            <figure className="essay__plate">
              <img
                src="/engineering/mrc-mask.png"
                alt="1-bit CCITT Group 4 mask with the portrait area punched out cleanly"
                loading="lazy"
              />
              <figcaption>
                <strong>2. 1-bit mask</strong> · 24 KB CCITT Group 4 (portrait
                region completely excluded)
              </figcaption>
            </figure>
            <figure className="essay__plate">
              <img
                src="/engineering/mrc-bg.png"
                alt="Background JPEG layer holding paper texture and smooth color portrait"
                loading="lazy"
              />
              <figcaption>
                <strong>3. Background plate</strong> · smooth JPEG holding paper
                and portrait shading
              </figcaption>
            </figure>
            <figure className="essay__plate">
              <img
                src="/engineering/mrc-final.png"
                alt="Final 66.4 KB MRC PDF rendered in PDFium"
                loading="lazy"
              />
              <figcaption>
                <strong>4. Output</strong> ·{" "}
                <span className="essay__ok">66.4 KB (-98.60%)</span> · SSIM
                0.9906 · Apple Vision OCR changed 1 of 1,520 chars (delta
                0.0007)
              </figcaption>
            </figure>
          </div>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <p className="essay__eyebrow">04 · Shared TrueType fonts</p>
          <h2 className="essay__h2">
            Why Word PDFs hide megabytes of unused letters
          </h2>
          <p>
            Two text styles can share one embedded font file. Trimming that font
            for only one style deletes letters needed by the other and turns
            headings into empty boxes.
          </p>
          <p>
            Word exports like <code>cc-2023-2023006.pdf</code> do this often.
            Running with <code>--no-fonts</code> stopped at 9.11% savings
            because most of the file was two full TrueType fonts shared between
            Unicode body text and Latin headings. Resma collects every glyph
            used across both consumers before trimming the font once.
          </p>
          <div className="essay__callout">
            <p className="essay__callout-label">How src/font_opt.rs does it</p>
            <p>
              We group every <code>/Type0</code> and{" "}
              <code>/WinAnsiEncoding</code> dictionary sharing a{" "}
              <code>/FontFile2</code> object, subset the union of glyph IDs once
              with <code>subsetter</code> (Apache-2.0), remap{" "}
              <code>/CIDToGIDMap</code>, and write a minimal Format-4 Unicode{" "}
              <code>cmap</code> back into the font. If PDFium detects any change
              in text or SSIM, the pass rolls back. On{" "}
              <code>cc-2023-2023006.pdf</code> (CSV row 263), savings jumped
              from 9.11% to 81.59% at SSIM 0.9995.
            </p>
          </div>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <p className="essay__eyebrow">05 · Scaling to 200 files</p>
          <h2 className="essay__h2">Four real bugs we caught</h2>
          <p>
            Our 30-PDF test looked clean. Scaling to 200 public files exposed
            four concrete failures.
          </p>
        </div>

        <div className="essay__wide">
          <div className="essay__bugs">
            <div className="essay__bug">
              <p className="essay__bug-tag">govdocs-005-005369.pdf</p>
              <h3>Infinite loop inside inline images</h3>
              <p>
                Binary bytes inside <code>BI..ID..EI</code> blocks held stray{" "}
                <code>)</code>, <code>&#123;</code>, and <code>&#125;</code>{" "}
                characters that stalled our tokenizer for 45 seconds. Advancing
                1 byte on stray delimiters cut both files under 1 second.
              </p>
            </div>
            <div className="essay__bug">
              <p className="essay__bug-tag">arxiv-2606.12684.pdf · row 203</p>
              <h3>Slow max-level Flate on 40 MB plots</h3>
              <p>
                Running <code>libdeflater</code> at level 12 on huge scientific
                plots timed out. Switching to level 6 above 2 MB finished in
                10.25 seconds balanced, saving 77.12% at SSIM 0.9995 (and 87.0%
                in small mode, row 403).
              </p>
            </div>
            <div className="essay__bug">
              <p className="essay__bug-tag">cc-2023-2023020.pdf</p>
              <h3>Inverted YCCK CMYK colors</h3>
              <p>
                Non-inverted Adobe YCCK streams without a <code>/Decode</code>{" "}
                array turned white paper black (SSIM 0.66). Dropping that unsafe
                fallback removed all sampled SSIM outliers below 0.90 across the
                597 processed runs.
              </p>
            </div>
            <div className="essay__bug">
              <p className="essay__bug-tag">AcroForm prototype</p>
              <h3>Flattening wiped form values</h3>
              <p>
                PDFium&apos;s <code>set_value</code> wrote visible text, yet{" "}
                <code>page.flatten()</code> erased the field because{" "}
                <code>/AP /N</code> appearance streams were not regenerated. We
                kept forms read-only in v0.1 and moved writing to v1.1.
              </p>
            </div>
          </div>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <p className="essay__eyebrow">06 · Honest gaps and reproduction</p>
          <h2 className="essay__h2">Where Hyper Compress still leads v0.1</h2>
          <p>
            On these 200 files, Hyper Compress <code>q150</code> (AGPL-3.0)
            saves 59.72% versus Resma balanced at 55.32% and small at 57.57%.
            Hyper&apos;s CSV reports SSIM without SSIMULACRA2, so we cannot
            compare SSIMULACRA2 directly. Major contributors to that 4.40
            percentage-point gap include four stream types v0.1 skips safely.
          </p>
          <ul className="essay__list">
            <li>
              JPEG2000 (<code>/JPXDecode</code>) images
            </li>
            <li>
              non-inverted Adobe YCCK CMYK without <code>/Decode</code>
            </li>
            <li>
              2D Group 3 CCITT (<code>K &gt; 0</code>) fax scans
            </li>
            <li>
              CFF and Type 1 (<code>/FontFile3</code>) font streams
            </li>
          </ul>
          <p>
            All four are queued for v0.2 under the same Poppler and SSIMULACRA2
            checks. To reproduce the 200-PDF run yourself, install Rust, Python
            3, and Poppler (<code>brew install poppler</code> or{" "}
            <code>apt install poppler-utils</code>). The macOS Preview and Apple
            Vision OCR checks are separate macOS-only measurements.
          </p>
          <pre>
            <code>{`git clone https://github.com/crafter-station/resmapdf
cd resmapdf
git checkout v0.1.0
cargo build --release --locked
./target/release/resma setup

python3 bench/fetch_200.py /tmp/resma-bench/meta /tmp/resma-bench/corpus_200
RESMA_BIN=./target/release/resma python3 bench/run_200.py \\
  /tmp/resma-bench/meta /tmp/resma-bench/corpus_200 /tmp/resma-bench/out_200 /tmp/resma-rerun.csv`}</code>
          </pre>
          <p className="essay__note">
            Every raw row lives in{" "}
            <a
              href={`${REPO_URL}/blob/main/bench/RESULTS_200.csv`}
              target="_blank"
              rel="noreferrer"
            >
              bench/RESULTS_200.csv
            </a>{" "}
            next to the MIT Rust source.
          </p>

          <div className="essay__waitlist">
            <WaitlistForm source="engineering-mrc-rdo" tone="paper" />
          </div>
        </div>
      </section>
    </article>
  );
}
