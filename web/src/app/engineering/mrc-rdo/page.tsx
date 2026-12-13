import { ScanCompare } from "@/components/ScanCompare";
import { REPO_URL, buildArticleGraph, buildPageMetadata } from "@/lib/seo";
import Link from "next/link";

export const metadata = buildPageMetadata({
  title: "Why macOS Preview can bloat PDFs, and how 3-layer MRC works",
  description:
    "Why Quartz enlarges compressed PDFs, how 3-layer CCITT Group 4 MRC protects portraits, how Word shares TrueType streams, and 200-PDF results.",
  path: "/engineering/mrc-rdo",
  type: "article",
  ogImage: "/og-mrc.png",
});

export default function EngineeringMrcRdoPage() {
  const graph = buildArticleGraph({
    path: "/engineering/mrc-rdo",
    headline: "Why macOS Preview can bloat PDFs, and how 3-layer MRC works",
    description:
      "Inside PDF compression mechanics: CTM on-page DPI, 3-layer CCITT Group 4 MRC with portrait exclusion, shared TrueType font subsetting, and 200 public PDFs.",
    breadcrumbs: [
      { name: "Home", path: "/" },
      { name: "Engineering note", path: "/engineering/mrc-rdo" },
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
          <Link href="/">resmapdf</Link>
          <span>/</span>
          <span>December 12, 2026</span>
          <span>·</span>
          <span>Railly Hugo</span>
          <span>·</span>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="essay__meta-accent"
          >
            MIT source and 200-PDF CSV
          </a>
        </div>

        <h1 className="essay__h1">
          Why macOS Preview can <em>bloat</em> PDFs, and how 3-layer MRC works
        </h1>

        <p className="essay__lede">
          I needed to shrink a scanned PDF under 2 MB without uploading it to a
          web tool. macOS Preview&apos;s &quot;Reduce File Size&quot; filter
          made the text muddy and, when I tested it across 30 real public PDFs
          (123.5 MB), made 16 of them larger, saved 13.55% overall, and crashed
          inside ImageIO with a <code>SIGSEGV</code> on{" "}
          <code>cc-2023-2023013.pdf</code>.
        </p>

        <p>
          Curious why so many PDF tools either bloat files or blur text, I built{" "}
          <a href={REPO_URL} target="_blank" rel="noreferrer">
            resma
          </a>
          , a small MIT-licensed Rust CLI on vendored <code>qpdf</code> and{" "}
          <code>pdfium</code> (zero GPL or AGPL code). Here is what happens
          inside real PDFs, how 3-layer Mixed Raster Content works in standard
          PDF 1.4, and four real bugs I hit testing 200 public files.
        </p>
      </header>

      <section className="essay__section">
        <div className="essay__col">
          <h2 className="essay__h2">
            Why Preview and naive compressors make PDFs larger
          </h2>
          <p>
            Most desktop and web compressors run one blind rule. They decode
            every image, downsample it to 150 DPI, and re-encode it as JPEG at
            quality 75 without checking whether the new stream is smaller than
            the original.
          </p>
          <p>
            Re-encoding an already compressed JPEG or a tiny 1-bit scan often
            inflates it. In my 200-PDF test set, Ghostscript enlarged 59 files
            at 150 DPI and 77 files in lossless mode for the same reason.
          </p>
          <p>
            Fixed DPI rules also ignore how big an image actually appears on the
            printed page. A PDF draws images inside a transformation matrix
            (CTM) pushed onto the page graphics stack.
          </p>
          <pre>
            <code>{`q 72 0 0 72 40 700 cm /Logo Do Q
% 72 PDF points = 1.0 inch wide on paper
% A 1600x1600 pixel /Logo drawn here sits at 1600 effective DPI`}</code>
          </pre>
          <p>
            A 1600 px logo in a 1-inch header can drop to 200 px with no visible
            loss, while a 2000 px schematic spanning an 8.5-inch page sits at
            235 DPI and turns unreadable if crushed. Walking <code>q</code>,{" "}
            <code>Q</code>, <code>cm</code>, and <code>Do</code> (including
            nested Form XObjects) gives the true printed inches of every image
            before compressing a byte.
          </p>
          <p>
            From there, <code>resma</code> evaluates candidate encodings in
            parallel with <code>rayon</code>, scores each against the original
            using <code>SSIMULACRA2</code>, and keeps the original stream if no
            candidate is smaller. When you pass <code>--target 2MB</code>, it
            spends bytes where they protect the most perceptual quality to land
            at or below the cap when reachable, or exits with code 3 reporting
            the smallest output that run found.
          </p>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <h2 className="essay__h2">
            Splitting a scan into three plates in standard PDF 1.4
          </h2>
          <p>
            JPEG is built for smooth photographs, not sharp black text. Around
            high-contrast letters, 8 by 8 DCT blocks create noisy halos that
            waste bytes and confuse OCR engines.
          </p>
          <p>
            Enterprise compressors like ABBYY and LuraTech solve this with Mixed
            Raster Content (MRC, ITU-T T.44). Instead of storing one heavy JPEG
            per scanned page, you split the page into three layers that every
            PDF viewer already supports.
          </p>
          <ol className="essay__list">
            <li>
              <strong>Background plate.</strong> Paper grain and smooth
              photographs stay in a small, low-resolution JPEG.
            </li>
            <li>
              <strong>Foreground plate.</strong> Ink colors (black type, red
              notary stamps, blue pen signatures) live in a tiny low-res color
              layer dilated slightly past letter edges so borders never show
              white fringes.
            </li>
            <li>
              <strong>1-bit mask.</strong> Crisp letter outlines are stored
              losslessly at high resolution with CCITT Group 4 fax compression
              using the MIT <code>fax</code> crate.
            </li>
          </ol>
          <p>
            To avoid rewriting arbitrary host page streams, <code>resma</code>{" "}
            mutates the original indirect image object in place into a unit-box{" "}
            <code>/Subtype /Form</code> XObject.
          </p>
          <pre>
            <code>{`q 1 0 0 1 0 0 cm /Bg Do Q
q 1 0 0 1 0 0 cm /Fg Do Q   % /Fg carries /Mask -> 1-bit CCITT Group 4`}</code>
          </pre>
          <p>
            Because PDF viewers execute <code>/Im0 Do</code> the same way
            whether <code>/Im0</code> is an Image or a Form, Apple Preview,
            Chrome, Acrobat, Poppler, and PDFium all render it with zero custom
            extensions.
          </p>
          <p>
            The classic failure mode of open-source MRC is a scanned page that
            also contains a color photograph, such as an ID card or product
            sheet. A global or local threshold drags dark parts of the portrait
            into the 1-bit mask and posterizes skin tones. In{" "}
            <code>src/mrc.rs</code>, I compare 24 by 24 tiles against the
            page&apos;s paper color, group connected smooth-tone tiles into a
            bounding box with a 2-tile margin, and clear that box out of the
            1-bit mask so the portrait stays smooth in <code>/Bg</code>.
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
                <strong>1. Input</strong> · 4.75 MB synthetic scan with embedded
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
                region completely punched out)
              </figcaption>
            </figure>
            <figure className="essay__plate">
              <img
                src="/engineering/mrc-bg.png"
                alt="Background JPEG layer holding paper texture and smooth color portrait"
                loading="lazy"
              />
              <figcaption>
                <strong>3. Background plate</strong> · smooth low-res JPEG
                keeping paper and portrait shading intact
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
                0.9906 · Apple Vision OCR differed by 1 of 1,520 chars (delta
                0.0007)
              </figcaption>
            </figure>
          </div>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <h2 className="essay__h2">
            Why Microsoft Word PDFs hide megabytes of unused glyphs
          </h2>
          <p>
            Two text styles inside one PDF can point to the exact same embedded
            font file. Trimming that font for only one style deletes glyphs
            needed by the other and turns headings into empty tofu boxes.
          </p>
          <p>
            Microsoft Word exports do this constantly. Inspecting{" "}
            <code>cc-2023-2023006.pdf</code> showed two separate font
            dictionaries referencing the same <code>/FontFile2</code> stream.
          </p>
          <pre>
            <code>{`12 0 obj << /Subtype /Type0    ... /FontFile2 48 0 R >>  % Unicode body text
19 0 obj << /Subtype /TrueType ... /FontFile2 48 0 R >>  % WinAnsi Latin headings`}</code>
          </pre>
          <p>
            Running with <code>--no-fonts</code> stopped at 9.11% savings
            because most of the file was two full TrueType fonts. In{" "}
            <code>src/font_opt.rs</code>, I group every <code>/Type0</code> and{" "}
            <code>/WinAnsiEncoding</code> dictionary sharing a{" "}
            <code>/FontFile2</code> object, take the union of all used glyphs,
            subset once with <code>subsetter</code> (Apache-2.0), remap{" "}
            <code>/CIDToGIDMap</code>, and write a minimal Format-4 Unicode{" "}
            <code>cmap</code> back into the font.
          </p>
          <p>
            Page content streams stay untouched, and if PDFium detects any
            change in extracted text or SSIM, the font pass rolls back. On{" "}
            <code>cc-2023-2023006.pdf</code> (CSV row 263), savings jumped from
            9.11% to 81.59% at SSIM 0.9995.
          </p>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <h2 className="essay__h2">Testing against 200 real public PDFs</h2>
          <p>
            Synthetic scans are easy to game. To test on messy real files, I
            pulled 200 public PDFs (257.3 MB across 55 arXiv papers, 75 SafeDocs
            web files, 65 US GovDocs scans, and 5 Internet Archive books) pinned
            by SHA-256 in <code>bench/CORPUS_200.sha256</code>. Every hash
            matches <code>bentopdf-hyper-compress</code> so each row compares
            directly against published numbers for Hyper Compress, Ghostscript,
            and qpdf.
          </p>
          <p>
            One file (<code>cc-2023-2023091.pdf</code>) is digitally signed, so{" "}
            <code>resma</code> skips it untouched by default (exit 4 unless you
            pass <code>--break-signatures</code>). Every one of the other 597
            outputs (199 files across 3 presets) passed sampled rendering in
            Poppler (<code>pdftoppm 26.08.0</code>, up to 3 pages per file),
            which <code>resma</code> never uses internally.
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
            (default checks sample up to 6 pages unless you pass{" "}
            <code>--verify-all</code>). Across the 5 Internet Archive scans
            together, Resma saved 27.20% balanced versus Hyper&apos;s 26.11%.
            Drag either slider to inspect two real public scans from the run.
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
          <h2 className="essay__h2">
            Four bugs that only showed up past 30 PDFs
          </h2>
          <p>
            My initial 30-file sample ran cleanly. Scaling to 200 public PDFs
            immediately broke four assumptions.
          </p>
        </div>

        <div className="essay__wide">
          <div className="essay__bugs">
            <div className="essay__bug">
              <p className="essay__bug-tag">govdocs-005-005369.pdf</p>
              <h3>Infinite loop inside inline images</h3>
              <p>
                Raw binary bytes inside <code>BI..ID..EI</code> blocks held
                stray <code>)</code>, <code>&#123;</code>, and{" "}
                <code>&#125;</code> delimiters that stalled the tokenizer for 45
                seconds. Advancing 1 byte on stray delimiters dropped both files
                under 1 second.
              </p>
            </div>
            <div className="essay__bug">
              <p className="essay__bug-tag">arxiv-2606.12684.pdf · row 203</p>
              <h3>Max-level Flate on 40 MB plots</h3>
              <p>
                Running <code>libdeflater</code> at level 12 on huge scientific
                figures timed out. Switching to level 6 above 2 MB finished in
                10.25 seconds balanced, saving 77.12% at SSIM 0.9995 (and 87.0%
                in small mode, row 403).
              </p>
            </div>
            <div className="essay__bug">
              <p className="essay__bug-tag">cc-2023-2023020.pdf</p>
              <h3>Inverted YCCK CMYK polarity</h3>
              <p>
                Non-inverted Adobe YCCK JPEGs without a <code>/Decode</code>{" "}
                array turned white paper black (SSIM 0.66). Removing that unsafe
                fallback cleared all sampled SSIM outliers below 0.90 across the
                597 processed runs.
              </p>
            </div>
            <div className="essay__bug">
              <p className="essay__bug-tag">AcroForm prototype</p>
              <h3>Flattening erased form values</h3>
              <p>
                PDFium&apos;s <code>set_value</code> wrote visible text, yet{" "}
                <code>page.flatten()</code> blanked the field because{" "}
                <code>/AP /N</code> appearance streams were not regenerated.
                Form inspection stays read-only in v0.1.
              </p>
            </div>
          </div>
        </div>
      </section>

      <section className="essay__section">
        <div className="essay__col">
          <h2 className="essay__h2">
            Where Hyper Compress still wins, and how to reproduce
          </h2>
          <p>
            Across these 200 files, Hyper Compress <code>q150</code> (AGPL-3.0)
            saves 59.72% versus <code>resma</code> balanced at 55.32% and small
            at 57.57%. Hyper&apos;s CSV reports SSIM without SSIMULACRA2, so
            those two scores are not directly comparable. Major contributors to
            that 4.40 percentage-point gap include four stream types v0.1 skips
            safely.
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
            To reproduce the 200-PDF benchmark yourself, install Rust, Python 3,
            and Poppler (<code>brew install poppler</code> or{" "}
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

          <div className="essay__callout">
            <p className="essay__callout-label">Source and broken PDFs</p>
            <p>
              The Rust source is MIT-licensed at{" "}
              <a href={REPO_URL} target="_blank" rel="noreferrer">
                crafter-station/resmapdf
              </a>
              , and all 600 benchmark rows live in{" "}
              <a
                href={`${REPO_URL}/blob/main/bench/RESULTS_200.csv`}
                target="_blank"
                rel="noreferrer"
              >
                bench/RESULTS_200.csv
              </a>
              . If you have a weird or malformed PDF that trips up{" "}
              <code>resma</code>, open an issue so I can add it to the v0.2 test
              set.
            </p>
          </div>
        </div>
      </section>
    </article>
  );
}
