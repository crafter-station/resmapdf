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
    <article className="max-w-3xl mx-auto px-5 py-14 space-y-12">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />

      <header className="space-y-4 border-b border-[var(--border,#27272d)] pb-8">
        <div className="flex flex-wrap items-center gap-2 text-xs text-[var(--muted,#a1a1aa)] font-mono">
          <Link href="/" className="hover:text-[var(--ink,#f4f4f5)]">
            ResmaPDF engineering
          </Link>
          <span>/</span>
          <span>December 12, 2026</span>
          <span>·</span>
          <span>Railly Hugo</span>
          <span>·</span>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="text-[var(--accent,#f5702e)] hover:underline"
          >
            MIT source and 200-PDF CSV
          </a>
        </div>

        <h1 className="text-3xl sm:text-4xl font-bold tracking-tight text-[var(--ink,#f4f4f5)] leading-tight">
          macOS Preview made 16 of 30 test PDFs larger, so we built an MIT Rust
          compressor
        </h1>

        <p className="text-base text-[var(--muted,#a1a1aa)]">
          We ran macOS Preview&apos;s built-in &quot;Reduce File Size&quot;
          filter on 30 real public PDFs totaling 123.5 MB. Preview made 16 of
          those files larger (53.3%), saved 13.55% overall, and crashed with a{" "}
          <code className="text-[var(--ink,#f4f4f5)]">SIGSEGV</code> inside
          Apple&apos;s ImageIO on{" "}
          <code className="text-[var(--ink,#f4f4f5)]">cc-2023-2023013.pdf</code>
          . Ghostscript made 59 out of 200 public test files larger at its 150
          DPI preset, and well-known alternatives like Ghostscript, MuPDF, and
          Hyper Compress use AGPL-3.0 or paid enterprise licenses.
        </p>

        <p className="text-base text-[var(--muted,#a1a1aa)]">
          We built ResmaPDF (the{" "}
          <code className="text-[var(--ink,#f4f4f5)]">resma</code> CLI) in Rust
          under the MIT license. It uses vendored{" "}
          <code className="text-[var(--ink,#f4f4f5)]">qpdf</code> (Apache-2.0)
          and <code className="text-[var(--ink,#f4f4f5)]">pdfium</code>{" "}
          (Apache-2.0) with zero GPL or AGPL dependencies. Below are the results
          from 200 public PDFs, the compression methods that made the
          difference, and four bugs we caught while scaling up.
        </p>
      </header>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[var(--ink,#f4f4f5)]">
          1. Why typical PDF compressors break files
        </h2>
        <p className="text-[var(--prose,#d4d4d8)]">
          Many desktop and web tools apply one blunt rule to every PDF. They
          shrink every embedded image to 150 DPI and re-save it as JPEG at
          quality 75. That rule causes four predictable problems.
        </p>
        <ul className="list-disc pl-5 space-y-2 text-[var(--prose,#d4d4d8)]">
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Wrong size per page.
            </strong>{" "}
            A 1600 by 1600 company logo drawn inside a 1-inch header sits at
            1600 effective DPI, while a 2000-pixel full-page diagram sits at 235
            DPI. Treating both the same wastes space on tiny logos and blurs
            diagrams.
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Blind re-saving.
            </strong>{" "}
            Preview re-encodes JPEGs that are already compressed without
            checking whether the result is smaller. That is why 16 of 30 test
            files came out bigger than the input.
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Blurry scanned text.
            </strong>{" "}
            JPEG works well on photographs, but it leaves noisy rings around
            sharp black letters. Those artifacts inflate file size and hurt OCR.
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Untouched font files.
            </strong>{" "}
            A four-page Microsoft Word invoice often embeds full copies of Arial
            or Calibri weighing 800 KB to 1.6 MB even when the document uses 52
            characters.
          </li>
        </ul>
        <p className="text-[var(--prose,#d4d4d8)]">
          ResmaPDF measures how large each image appears on the printed page
          before touching a byte. It walks the page transform stack (
          <code className="text-[var(--ink,#f4f4f5)]">q</code>,{" "}
          <code className="text-[var(--ink,#f4f4f5)]">Q</code>,{" "}
          <code className="text-[var(--ink,#f4f4f5)]">cm</code>, and{" "}
          <code className="text-[var(--ink,#f4f4f5)]">Do</code>) to compute real
          inches on the page. Then it tries several encodings in parallel with{" "}
          <code className="text-[var(--ink,#f4f4f5)]">rayon</code> and scores
          each one against the original using{" "}
          <code className="text-[var(--ink,#f4f4f5)]">SSIMULACRA2</code>, a
          metric designed around how human eyes notice blur and ringing.
        </p>
        <p className="text-[var(--prose,#d4d4d8)]">
          When you pass a cap like{" "}
          <code className="text-[var(--ink,#f4f4f5)]">--target 2MB</code>, Resma
          aims for an output at or below that cap when reachable, spending bytes
          where they protect the most visual quality. If the run cannot reach
          the cap under the quality floor, it exits with code 3 and reports the
          smallest output this run found.
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[var(--ink,#f4f4f5)]">
          2. Results across 200 real public PDFs
        </h2>
        <p className="text-[var(--prose,#d4d4d8)]">
          Clean synthetic fixtures hide messy production files. We pulled 200
          public PDFs totaling 257.3 MB from four open collections (55 arXiv
          papers, 75 SafeDocs web PDFs, 65 US government GovDocs files, and 5
          Internet Archive scanned books). Every file matches the exact SHA-256
          hashes pinned in{" "}
          <code className="text-[var(--ink,#f4f4f5)]">
            bench/CORPUS_200.sha256
          </code>{" "}
          and in{" "}
          <code className="text-[var(--ink,#f4f4f5)]">
            bentopdf-hyper-compress
          </code>{" "}
          so we could compare row by row against published numbers for Hyper
          Compress, Ghostscript, and qpdf.
        </p>
        <p className="text-[var(--prose,#d4d4d8)]">
          One file in the 200-PDF set (
          <code className="text-[var(--ink,#f4f4f5)]">cc-2023-2023091.pdf</code>
          ) carries a digital signature. Resma leaves signed PDFs untouched by
          default (exit 4 unless you pass{" "}
          <code className="text-[var(--ink,#f4f4f5)]">--break-signatures</code>
          ). For every one of the other 199 files across all 3 presets (597
          processed outputs), we rendered up to 3 sampled pages (first, middle,
          and last) independently with Poppler (
          <code className="text-[var(--ink,#f4f4f5)]">pdftoppm 26.08.0</code>).
          Resma never uses Poppler internally.
        </p>

        <div className="overflow-x-auto rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)]">
          <table>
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
                <td className="font-mono text-[var(--ink,#f4f4f5)]">
                  resma lossless
                </td>
                <td>MIT</td>
                <td className="font-mono">18.35%</td>
                <td className="font-mono">16.48%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono text-[var(--ok,#34d399)]">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[var(--muted,#a1a1aa)]">
                  hyper:lossless
                </td>
                <td>AGPL-3.0</td>
                <td className="font-mono">19.94%</td>
                <td className="font-mono">23.19%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[var(--muted,#a1a1aa)]">
                  gs:lossless
                </td>
                <td>AGPL-3.0</td>
                <td className="font-mono">14.61%</td>
                <td className="font-mono">8.50%</td>
                <td className="font-mono">0.9950</td>
                <td className="font-mono text-red-400">0 / 77</td>
              </tr>
              <tr>
                <td className="font-mono text-[var(--muted,#a1a1aa)]">
                  qpdf:lossless
                </td>
                <td>Apache-2.0</td>
                <td className="font-mono">9.32%</td>
                <td className="font-mono">7.50%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono">0 / 2</td>
              </tr>
              <tr className="bg-[var(--surface-2,#1d1d22)]">
                <td className="font-mono text-[var(--ink,#f4f4f5)] font-semibold">
                  resma balanced
                </td>
                <td>MIT</td>
                <td className="font-mono text-[var(--ok,#34d399)]">55.32%</td>
                <td className="font-mono">39.90%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono text-[var(--ok,#34d399)]">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[var(--muted,#a1a1aa)]">
                  hyper:q150
                </td>
                <td>AGPL-3.0</td>
                <td className="font-mono">59.72%</td>
                <td className="font-mono">56.42%</td>
                <td className="font-mono">0.9990</td>
                <td className="font-mono">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[var(--muted,#a1a1aa)]">
                  gs:q150
                </td>
                <td>AGPL-3.0</td>
                <td className="font-mono">45.49%</td>
                <td className="font-mono">31.26%</td>
                <td className="font-mono">0.9890</td>
                <td className="font-mono text-red-400">0 / 59</td>
              </tr>
              <tr>
                <td className="font-mono text-[var(--ink,#f4f4f5)]">
                  resma small
                </td>
                <td>MIT</td>
                <td className="font-mono">57.57%</td>
                <td className="font-mono">42.63%</td>
                <td className="font-mono">0.9999</td>
                <td className="font-mono text-[var(--ok,#34d399)]">0 / 0</td>
              </tr>
            </tbody>
          </table>
        </div>

        <p className="text-sm text-[var(--muted,#a1a1aa)]">
          Resma medians in the table are over the 199 processed files (excluding
          the 1 skipped signed file). Across all 3 presets, 597 sampled Poppler
          checks passed with zero failures and zero grown files. On the balanced
          preset, measured median runtime was 0.87 seconds per file (0.86
          seconds including the signed skip) and measured median SSIMULACRA2 was
          94.03 (94.59 including the skip; default Resma verification samples up
          to 6 pages unless you pass{" "}
          <code className="text-[var(--ink,#f4f4f5)]">--verify-all</code>).
          Across the 5-file Internet Archive scanned-book cohort, Resma saved
          27.20% balanced versus Hyper&apos;s 26.11%, and 10.36% lossless versus
          9.55%.
        </p>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2">
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-3 space-y-2">
            <img
              src="/engineering/govdocs-orig.png"
              alt="Original GovDocs scanned page 9 before compression"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-xs text-[var(--muted,#a1a1aa)] font-mono">
              GovDocs scan (govdocs-005-005004.pdf p9) · Original 3.54 MB
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-3 space-y-2">
            <img
              src="/engineering/govdocs-resma.png"
              alt="GovDocs scanned page 9 compressed with ResmaPDF balanced preset"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-xs text-[var(--ok,#34d399)] font-mono">
              ResmaPDF balanced · 753 KB (-78.75%) · CSV row 334 · SSIM 0.9791
            </figcaption>
          </figure>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-3 space-y-2">
            <img
              src="/engineering/ia-orig.png"
              alt="Original 1944 Internet Archive scanned book page 6"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-xs text-[var(--muted,#a1a1aa)] font-mono">
              1944 book scan (ia-Simplesabotage.pdf p6) · Original 2.28 MB
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-3 space-y-2">
            <img
              src="/engineering/ia-resma.png"
              alt="1944 Internet Archive scanned book page 6 after ResmaPDF balanced compression"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-xs text-[var(--ok,#34d399)] font-mono">
              ResmaPDF balanced · 774 KB (-66.08%) · CSV row 400 · SSIM 0.967
            </figcaption>
          </figure>
        </div>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[var(--ink,#f4f4f5)]">
          3. Shrinking scans 70x without blurring text or ruining photos
        </h2>
        <p className="text-[var(--prose,#d4d4d8)]">
          Enterprise compressors like ABBYY and LuraTech have used Mixed Raster
          Content (MRC) for years behind $1,000 to $10,000 yearly licenses.
          Instead of saving a scanned page as one heavy JPEG, MRC splits the
          page into three standard PDF layers.
        </p>
        <ol className="list-decimal pl-5 space-y-1.5 text-[var(--prose,#d4d4d8)]">
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">Background.</strong>{" "}
            Smooth paper texture and embedded photographs stay in a small,
            low-resolution JPEG.
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">Foreground.</strong>{" "}
            Ink colors like black type, red stamps, and blue pen signatures sit
            in a small color layer expanded slightly past letter edges to stop
            white fringes.
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">1-bit mask.</strong>{" "}
            The sharp outline of every letter is stored at high resolution as a
            lossless 1-bit CCITT Group 4 fax mask using the MIT{" "}
            <code className="text-[var(--ink,#f4f4f5)]">fax</code> crate.
          </li>
        </ol>
        <p className="text-[var(--prose,#d4d4d8)]">
          Resma replaces the original image object in place with a standard PDF
          1.4 Form XObject that draws the background first and stamps the masked
          foreground on top. The rest of the page stays untouched, and Preview,
          Chrome, Acrobat, Poppler, and PDFium all render it natively.
        </p>
        <pre>
          <code>{`q 1 0 0 1 0 0 cm /Bg Do Q
q 1 0 0 1 0 0 cm /Fg Do Q   % /Fg carries /Mask -> 1-bit CCITT Group 4 /ImageMask`}</code>
        </pre>
        <p className="text-[var(--prose,#d4d4d8)]">
          The tricky case is a scanned page that also holds a color photo, such
          as an ID card or product sheet. A simple black-and-white cutoff turns
          dark parts of the photo into 1-bit ink and ruins smooth shading. In{" "}
          <code className="text-[var(--ink,#f4f4f5)]">src/mrc.rs</code>, we
          check 24 by 24 pixel tiles against the page&apos;s paper color, group
          connected smooth-tone tiles into a bounding rectangle with a 2-tile
          margin, and clear that rectangle out of the 1-bit mask. The photo
          stays smooth in the background layer while text and ink stamps stay
          sharp.
        </p>

        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 pt-2">
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-orig.png"
              alt="Original 4.75 MB scanned contract with color portrait, red stamp, and blue signature"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-[11px] text-[var(--muted,#a1a1aa)] font-mono">
              1. Input · 4.75 MB
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-mask.png"
              alt="1-bit CCITT Group 4 mask cleanly excluding the embedded portrait region"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-[11px] text-[var(--accent,#f5702e)] font-mono">
              2. 1-bit mask · 24 KB (portrait excluded)
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-bg.png"
              alt="Background JPEG layer holding smooth paper and color portrait"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-[11px] text-[var(--muted,#a1a1aa)] font-mono">
              3. Background layer (keeps portrait smooth)
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[var(--border,#27272d)] bg-[var(--surface,#161619)] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-final.png"
              alt="Final 66.4 KB MRC PDF rendered in PDFium"
              className="w-full rounded border border-[var(--border,#27272d)]"
            />
            <figcaption className="text-[11px] text-[var(--ok,#34d399)] font-mono">
              4. Output · 66.4 KB (-98.60%, SSIM 0.9906)
            </figcaption>
          </figure>
        </div>

        <p className="text-sm text-[var(--muted,#a1a1aa)]">
          We also checked OCR output on this synthetic scan with Apple Vision (
          <code className="text-[var(--ink,#f4f4f5)]">
            VNRecognizeTextRequest
          </code>
          , accurate mode, language correction off, macOS-only check). Comparing
          OCR text from the 4.75 MB input and the 66.4 KB output showed a
          Levenshtein edit distance of 1 character out of 1,520 characters (
          <code className="text-[var(--ink,#f4f4f5)]">CER_delta = 0.0007</code>
          ).
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[var(--ink,#f4f4f5)]">
          4. Why Word PDFs hide megabytes of unused letters
        </h2>
        <p className="text-[var(--prose,#d4d4d8)]">
          Two text styles in a PDF can share one embedded font file. Trimming
          that font for only one style can delete letters needed by the other
          and turn headings into empty boxes.
        </p>
        <p className="text-[var(--prose,#d4d4d8)]">
          That happened on corporate Word exports like{" "}
          <code className="text-[var(--ink,#f4f4f5)]">cc-2023-2023006.pdf</code>
          . Running with{" "}
          <code className="text-[var(--ink,#f4f4f5)]">--no-fonts</code> stopped
          at 9.11% savings because most of the file was two embedded TrueType
          fonts. Word writes two separate font entries that point to the same
          font binary, one for Unicode body text and one for basic Latin
          headings. Resma collects every character used by both entries before
          trimming the font once, keeping all needed letters and leaving page
          text untouched.
        </p>
        <p className="text-sm text-[var(--muted,#a1a1aa)]">
          Implementation note. In{" "}
          <code className="text-[var(--ink,#f4f4f5)]">src/font_opt.rs</code>, we
          group all <code className="text-[var(--ink,#f4f4f5)]">/Type0</code>{" "}
          and{" "}
          <code className="text-[var(--ink,#f4f4f5)]">/WinAnsiEncoding</code>{" "}
          dictionaries that reference the same{" "}
          <code className="text-[var(--ink,#f4f4f5)]">/FontFile2</code> object,
          subset the union of glyph IDs once with{" "}
          <code className="text-[var(--ink,#f4f4f5)]">subsetter</code>{" "}
          (Apache-2.0), remap{" "}
          <code className="text-[var(--ink,#f4f4f5)]">/CIDToGIDMap</code>, and
          re-inject a minimal Format-4 Unicode{" "}
          <code className="text-[var(--ink,#f4f4f5)]">cmap</code> table. If
          PDFium detects any change in extracted text or page similarity, Resma
          rolls the font pass back. On{" "}
          <code className="text-[var(--ink,#f4f4f5)]">cc-2023-2023006.pdf</code>{" "}
          (CSV row 263), balanced savings jumped from 9.11% with{" "}
          <code className="text-[var(--ink,#f4f4f5)]">--no-fonts</code> to
          81.59% at SSIM 0.9995 (Hyper q150 scored 81.5% at SSIM 0.987).
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[var(--ink,#f4f4f5)]">
          5. Four real bugs we hit scaling from 30 to 200 PDFs
        </h2>
        <p className="text-[var(--prose,#d4d4d8)]">
          Our 30-PDF test looked clean until we ran 200 real files. Scaling
          exposed four concrete edge cases.
        </p>
        <ol className="list-decimal pl-5 space-y-2.5 text-[var(--prose,#d4d4d8)]">
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Infinite loop inside inline images.
            </strong>{" "}
            Two GovDocs files hung for 45 seconds in our stream parser because
            raw binary bytes inside{" "}
            <code className="text-[var(--ink,#f4f4f5)]">BI..ID..EI</code> blocks
            contained stray <code className="text-[var(--ink,#f4f4f5)]">)</code>
            , <code className="text-[var(--ink,#f4f4f5)]">&#123;</code>, and{" "}
            <code className="text-[var(--ink,#f4f4f5)]">&#125;</code> bytes that
            froze the cursor. Advancing 1 byte on stray delimiters dropped those
            two files to under 1 second.
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Slow max-level Flate on huge plots.
            </strong>{" "}
            Running{" "}
            <code className="text-[var(--ink,#f4f4f5)]">libdeflater</code> at
            level 12 on 40 MB uncompressed RGB scientific figures timed out on{" "}
            <code className="text-[var(--ink,#f4f4f5)]">
              arxiv-2606.12684.pdf
            </code>{" "}
            (9.06 MB). Dropping to level 6 above 2 MB finished in 10.25 seconds
            during the parallel 200-PDF balanced run (CSV row 203), saving
            77.12% at SSIM 0.9995 (and 87.0% in small mode, CSV row 403, versus
            Hyper q150 at 54.0%).
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Inverted YCCK CMYK colors.
            </strong>{" "}
            Adobe YCCK JPEGs with{" "}
            <code className="text-[var(--ink,#f4f4f5)]">
              /Decode [1 0 1 0 1 0 1 0]
            </code>{" "}
            decoded fine, but non-inverted YCCK streams turned white paper black
            in{" "}
            <code className="text-[var(--ink,#f4f4f5)]">
              cc-2023-2023020.pdf
            </code>{" "}
            (SSIM 0.66). Removing that fallback eliminated all sampled SSIM
            outliers below 0.90 across the 597 processed runs.
          </li>
          <li>
            <strong className="text-[var(--ink,#f4f4f5)]">
              Blanked form values on flatten.
            </strong>{" "}
            During our AcroForm prototype, PDFium&apos;s{" "}
            <code className="text-[var(--ink,#f4f4f5)]">set_value</code> wrote
            visible text, yet{" "}
            <code className="text-[var(--ink,#f4f4f5)]">page.flatten()</code>{" "}
            wiped the field blank because appearance streams (
            <code className="text-[var(--ink,#f4f4f5)]">/AP /N</code>) were not
            regenerated. We kept form inspection read-only in v0.1 and moved
            form writing to v1.1.
          </li>
        </ol>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[var(--ink,#f4f4f5)]">
          6. Where Hyper Compress still beats v0.1
        </h2>
        <p className="text-[var(--prose,#d4d4d8)]">
          Across all 200 PDFs, Hyper Compress{" "}
          <code className="text-[var(--ink,#f4f4f5)]">q150</code> (AGPL-3.0)
          saves 59.72% overall while Resma v0.1 saves 55.32% in balanced mode
          and 57.57% in small mode. Hyper&apos;s published CSV reports SSIM but
          not SSIMULACRA2, so we cannot compare SSIMULACRA2 directly. Major
          contributors to that 4.40 percentage-point savings gap in balanced
          mode include four stream formats that v0.1 skips safely instead of
          risking broken output.
        </p>
        <ul className="list-disc pl-5 space-y-1.5 text-[var(--prose,#d4d4d8)]">
          <li>
            JPEG2000 (
            <code className="text-[var(--ink,#f4f4f5)]">/JPXDecode</code>)
            images
          </li>
          <li>
            non-inverted Adobe YCCK CMYK streams without a{" "}
            <code className="text-[var(--ink,#f4f4f5)]">/Decode</code> array
          </li>
          <li>
            2D Group 3 CCITT (
            <code className="text-[var(--ink,#f4f4f5)]">K &gt; 0</code>) fax
            scans
          </li>
          <li>
            CFF and Type 1 (
            <code className="text-[var(--ink,#f4f4f5)]">/FontFile3</code>) font
            streams
          </li>
        </ul>
        <p className="text-[var(--prose,#d4d4d8)]">
          All four are queued for v0.2 under the same Poppler and SSIMULACRA2
          verification suite.
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[var(--ink,#f4f4f5)]">
          7. Reproduce the 200-PDF benchmark yourself
        </h2>
        <p className="text-sm text-[var(--muted,#a1a1aa)]">
          Prerequisites are Rust, Python 3, and Poppler (
          <code className="text-[var(--ink,#f4f4f5)]">
            brew install poppler
          </code>{" "}
          or{" "}
          <code className="text-[var(--ink,#f4f4f5)]">
            apt install poppler-utils
          </code>
          ). The exact 200 filenames and SHA-256 hashes are pinned in{" "}
          <code className="text-[var(--ink,#f4f4f5)]">
            bench/CORPUS_200.sha256
          </code>
          . The macOS Preview and Apple Vision OCR checks are separate
          macOS-only measurements not run by this script.
        </p>
        <pre>
          <code>{`git clone https://github.com/crafter-station/resmapdf
cd resmapdf
git checkout v0.1.0
cargo build --release --locked
./target/release/resma setup

# Fetch and SHA-256-verify the exact 200 pinned public PDFs
python3 bench/fetch_200.py /tmp/resma-bench/meta /tmp/resma-bench/corpus_200

# Run all 3 presets into a fresh CSV (requires pdfinfo and pdftoppm)
RESMA_BIN=./target/release/resma python3 bench/run_200.py \
  /tmp/resma-bench/meta /tmp/resma-bench/corpus_200 /tmp/resma-bench/out_200 /tmp/resma-rerun.csv`}</code>
        </pre>
        <p className="text-sm text-[var(--muted,#a1a1aa)]">
          Every raw row from our published run lives in{" "}
          <a
            href={`${REPO_URL}/blob/main/bench/RESULTS_200.csv`}
            target="_blank"
            rel="noreferrer"
            className="text-[var(--accent,#f5702e)] hover:underline"
          >
            bench/RESULTS_200.csv
          </a>{" "}
          next to the MIT Rust source code.
        </p>
      </section>

      <WaitlistForm source="engineering-mrc-rdo" />
    </article>
  );
}
