import { WaitlistForm } from "@/components/WaitlistForm";
import {
  PUBLISHED_DATE,
  REPO_URL,
  buildArticleGraph,
  buildPageMetadata,
} from "@/lib/seo";
import Link from "next/link";

export const metadata = buildPageMetadata({
  title: "Why macOS Preview Grows Half Your PDFs",
  description:
    "How we built ResmaPDF in MIT Rust with region-aware 3-layer MRC, Word TrueType union subsetting, and SSIMULACRA2 RDO across 200 real public PDFs.",
  path: "/engineering/mrc-rdo",
  type: "article",
});

export default function EngineeringMrcRdoPage() {
  const graph = buildArticleGraph({
    path: "/engineering/mrc-rdo",
    headline:
      "Why macOS Preview Grows Half Your PDFs (and Building an MIT Rust PDF Compressor with 3-Layer MRC)",
    description:
      "Empirical measurements on 200 real public PDFs (600 runs), picture-excluding CCITT Group 4 MRC, TrueType union subsetting, and Apple Vision OCR CER_delta verification.",
    breadcrumbs: [
      { name: "Home", path: "/" },
      { name: "Engineering: MRC & RDO", path: "/engineering/mrc-rdo" },
    ],
  });

  return (
    <article className="max-w-3xl mx-auto px-5 py-14 space-y-12">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />

      <header className="space-y-4 border-b border-[#27272d] pb-8">
        <div className="flex flex-wrap items-center gap-2 text-xs text-[#a1a1aa] font-mono">
          <Link href="/" className="hover:text-[#f4f4f5]">
            ResmaPDF Engineering
          </Link>
          <span>/</span>
          <span>{PUBLISHED_DATE}</span>
          <span>·</span>
          <span>Railly Hugo</span>
          <span>·</span>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="text-[#f5702e] hover:underline"
          >
            MIT Source &amp; 200-PDF CSV
          </a>
        </div>

        <h1 className="text-3xl sm:text-4xl font-bold tracking-tight text-[#f4f4f5] leading-tight">
          Why macOS Preview grows half your PDFs, and building an MIT Rust
          compressor with 3-layer MRC
        </h1>

        <p className="text-base text-[#a1a1aa]">
          When we ran macOS Preview&apos;s built-in Quartz &quot;Reduce File
          Size&quot; filter across 30 real public PDFs (123.5 MB from arXiv,
          SafeDocs, GovDocs, and Internet Archive), it enlarged 16 of them
          (53.3%), saved only 13.55% overall, and crashed with a{" "}
          <code className="text-[#f4f4f5]">SIGSEGV</code> inside Apple&apos;s
          ImageIO on <code className="text-[#f4f4f5]">cc-2023-2023013.pdf</code>
          . Ghostscript enlarged 59 out of 200 files. And the best modern PDF
          compressors are either enterprise binaries or AGPL-3.0.
        </p>
        <p className="text-base text-[#a1a1aa]">
          So we built <strong className="text-[#f4f4f5]">ResmaPDF</strong> (
          <code className="text-[#f4f4f5]">resma</code>): a standalone MIT Rust
          CLI built on vendored <code className="text-[#f4f4f5]">qpdf</code>{" "}
          (Apache-2.0) and <code className="text-[#f4f4f5]">pdfium</code>{" "}
          (Apache-2.0) with zero GPL or AGPL dependencies. Here is every
          algorithm, visual layer teardown, bug post-mortem, and honest
          limitation from scaling it to 200 real public PDFs (600 runs).
        </p>
      </header>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[#f4f4f5]">
          1. The blind DPI hammer problem
        </h2>
        <p className="text-[#d4d4d8]">
          Almost every desktop and web PDF compressor applies the same blind
          heuristic: resample every embedded image to 150 DPI and re-encode at
          JPEG quality 75. That fails in four predictable ways:
        </p>
        <ul className="list-disc pl-5 space-y-2 text-[#d4d4d8]">
          <li>
            <strong className="text-[#f4f4f5]">
              It ignores rendered on-page inches.
            </strong>{" "}
            A 1600x1600 company logo drawn inside a 1-inch box is 1600 effective
            DPI, while a 2000px full-page schematic is 235 DPI. Treating them
            identically wastes bytes on logos or destroys diagrams.
          </li>
          <li>
            <strong className="text-[#f4f4f5]">
              It re-encodes already-compressed JPEGs blindly.
            </strong>{" "}
            Quartz re-serializes streams without checking monotonicity, which is
            why 16 out of 30 real PDFs came out larger than the input.
          </li>
          <li>
            <strong className="text-[#f4f4f5]">
              It uses lossy JPEG on scanned text.
            </strong>{" "}
            Ringing artifacts around crisp black letters inflate file size and
            degrade downstream OCR accuracy.
          </li>
          <li>
            <strong className="text-[#f4f4f5]">
              It ignores embedded fonts.
            </strong>{" "}
            A 4-page Microsoft Word invoice frequently embeds two full copies of
            Arial or Calibri totaling 800 KB to 1.6 MB even though the page uses
            52 glyphs.
          </li>
        </ul>
        <p className="text-[#d4d4d8]">
          In <code className="text-[#f4f4f5]">resma</code>, we inverted the
          contract. First, we parse the PDF content stream CTM stack (
          <code className="text-[#f4f4f5]">q</code> /{" "}
          <code className="text-[#f4f4f5]">Q</code> /{" "}
          <code className="text-[#f4f4f5]">cm</code> /{" "}
          <code className="text-[#f4f4f5]">Do</code>, recursing through Form
          XObjects) to compute the exact physical inch dimensions of every
          image. Next, we generate a Pareto frontier of candidate encodings in
          parallel via <code className="text-[#f4f4f5]">rayon</code>, score each
          candidate against the original rendered size using{" "}
          <code className="text-[#f4f4f5]">SSIMULACRA2</code> (BSD-2-Clause),
          and run a Lagrangian rate-distortion allocator when you pass an exact
          budget like <code className="text-[#f4f4f5]">--target 2MB</code>.
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[#f4f4f5]">
          2. 200 Real Public PDFs (257.3 MB, 600 Resma runs)
        </h2>
        <p className="text-[#d4d4d8]">
          Synthetic benchmarks hide real-world PDF horrors. We downloaded 200
          real public PDFs (55 arXiv papers, 75 SafeDocs Common Crawl PDFs, 65
          GovDocs government files, and 5 Internet Archive scanned books)
          verified byte-for-byte against the published SHA-256 hashes in{" "}
          <code className="text-[#f4f4f5]">bentopdf-hyper-compress</code>{" "}
          <code className="text-[#f4f4f5]">MANIFEST.csv</code>, compared 1:1
          against its published{" "}
          <code className="text-[#f4f4f5]">RESULTS.csv</code> rows, and
          validated every single output independently with Poppler (
          <code className="text-[#f4f4f5]">pdftoppm 26.08.0</code>), which{" "}
          <code className="text-[#f4f4f5]">resma</code> never uses internally.
        </p>

        <div className="overflow-x-auto rounded-xl border border-[#27272d] bg-[#161619]">
          <table>
            <thead>
              <tr>
                <th>Engine</th>
                <th>License</th>
                <th>Saved (257.3 MB)</th>
                <th>Median Saved</th>
                <th>Median SSIM</th>
                <th>Fails / Grown</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma lossless</td>
                <td>MIT</td>
                <td className="font-mono">18.35%</td>
                <td className="font-mono">16.44%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono text-[#34d399]">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">hyper:lossless</td>
                <td>AGPL-3.0</td>
                <td className="font-mono">19.94%</td>
                <td className="font-mono">23.19%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">gs:lossless</td>
                <td>AGPL-3.0</td>
                <td className="font-mono">14.61%</td>
                <td className="font-mono">8.50%</td>
                <td className="font-mono">0.9950</td>
                <td className="font-mono text-red-400">0 / 77</td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">qpdf:lossless</td>
                <td>Apache-2.0</td>
                <td className="font-mono">9.32%</td>
                <td className="font-mono">7.50%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono">0 / 2</td>
              </tr>
              <tr className="bg-[#1d1d22]">
                <td className="font-mono text-[#f4f4f5] font-semibold">
                  resma balanced
                </td>
                <td>MIT</td>
                <td className="font-mono text-[#34d399]">55.32%</td>
                <td className="font-mono">39.48%</td>
                <td className="font-mono">1.0000</td>
                <td className="font-mono text-[#34d399]">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">hyper:q150</td>
                <td>AGPL-3.0</td>
                <td className="font-mono">59.72%</td>
                <td className="font-mono">56.42%</td>
                <td className="font-mono">0.9990</td>
                <td className="font-mono">0 / 0</td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">gs:q150</td>
                <td>AGPL-3.0</td>
                <td className="font-mono">45.49%</td>
                <td className="font-mono">31.26%</td>
                <td className="font-mono">0.9890</td>
                <td className="font-mono text-red-400">0 / 59</td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma small</td>
                <td>MIT</td>
                <td className="font-mono">57.57%</td>
                <td className="font-mono">42.20%</td>
                <td className="font-mono">0.9999</td>
                <td className="font-mono text-[#34d399]">0 / 0</td>
              </tr>
            </tbody>
          </table>
        </div>

        <p className="text-sm text-[#a1a1aa]">
          Across all 600 Resma runs (200 PDFs x 3 presets): 0 failures, 0
          enlarged files, 0 visual anomalies (SSIM &lt; 0.90), and 600 / 600
          independent Poppler renders passed. Median latency is 0.86 s per file
          at median SSIMULACRA2 94.59 on balanced. On Internet Archive scanned
          books (<code className="text-[#f4f4f5]">ia</code>), Resma beats Hyper
          Compress in both lossless (10.36% vs 9.55%) and balanced (27.20% vs
          26.11%).
        </p>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pt-2">
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-3 space-y-2">
            <img
              src="/engineering/govdocs-orig.png"
              alt="Original GovDocs scanned page 9 before compression"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-xs text-[#a1a1aa] font-mono">
              Real GovDocs scan (govdocs-005-005004.pdf p9) · Original 3.54 MB
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-3 space-y-2">
            <img
              src="/engineering/govdocs-resma.png"
              alt="GovDocs scanned page 9 compressed with ResmaPDF balanced preset"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-xs text-[#34d399] font-mono">
              ResmaPDF balanced · 751 KB (-78.8%) · Apple Vision CER_delta
              0.0019
            </figcaption>
          </figure>
        </div>

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-3 space-y-2">
            <img
              src="/engineering/ia-orig.png"
              alt="Original 1944 Internet Archive scanned book page 6"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-xs text-[#a1a1aa] font-mono">
              Real 1944 book scan (ia-Simplesabotage.pdf p6) · Original 2.28 MB
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-3 space-y-2">
            <img
              src="/engineering/ia-resma.png"
              alt="1944 Internet Archive scanned book page 6 after ResmaPDF balanced compression"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-xs text-[#34d399] font-mono">
              ResmaPDF balanced · 901 KB (-60.5%) · 100% Poppler &amp; PDFKit OK
            </figcaption>
          </figure>
        </div>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[#f4f4f5]">
          3. Region-Aware 3-Layer MRC inside standard PDF 1.4
        </h2>
        <p className="text-[#d4d4d8]">
          Mixed Raster Content (MRC, ITU-T T.44) has lived inside $1,000 to
          $10,000/yr enterprise PDF compressors like ABBYY and LuraTech for two
          decades. The core idea is simple: split a scanned page into three
          layers:
        </p>
        <ol className="list-decimal pl-5 space-y-1.5 text-[#d4d4d8]">
          <li>
            <strong className="text-[#f4f4f5]">Background (Bg):</strong> smooth
            paper texture and continuous-tone photographs at low DPI in JPEG.
          </li>
          <li>
            <strong className="text-[#f4f4f5]">Foreground (Fg):</strong> ink
            colors (black text, red notary stamps, blue pen signatures) with
            morphological dilation so there are zero white halos at glyph edges.
          </li>
          <li>
            <strong className="text-[#f4f4f5]">1-bit Mask:</strong> high-DPI
            text and line-art mask compressed losslessly with{" "}
            <code className="text-[#f4f4f5]">CCITT Group 4</code> (
            <code className="text-[#f4f4f5]">fax</code> crate, MIT) as a PDF{" "}
            <code className="text-[#f4f4f5]">/ImageMask true</code>.
          </li>
        </ol>
        <p className="text-[#d4d4d8]">
          To avoid rewriting arbitrary host page content streams, we mutate the
          original indirect image object in place into a{" "}
          <code className="text-[#f4f4f5]">/Subtype /Form</code> XObject with
          unit <code className="text-[#f4f4f5]">/BBox [0 0 1 1]</code>:
        </p>
        <pre>
          <code>{`q 1 0 0 1 0 0 cm /Bg Do Q
q 1 0 0 1 0 0 cm /Fg Do Q   % /Fg carries /Mask -> 1-bit CCITT Group 4 /ImageMask`}</code>
        </pre>
        <p className="text-[#d4d4d8]">
          Every PDF viewer on earth (Apple Preview/PDFKit, PDFium, Chrome,
          Poppler, Adobe Acrobat) already renders a Form XObject wherever the
          page invokes <code className="text-[#f4f4f5]">/Im0 Do</code>.
        </p>
        <p className="text-[#d4d4d8]">
          The hard part of MRC is{" "}
          <strong className="text-[#f4f4f5]">
            embedded photos inside scanned pages
          </strong>
          . A naive Sauvola threshold pulls dark pixels from a passport or
          product photo into the 1-bit mask and posterizes the photo. In{" "}
          <code className="text-[#f4f4f5]">src/mrc.rs</code>, we segment 24x24
          tiles against the page&apos;s global 85th-percentile paper color, run
          connected-component labeling over continuous-tone tiles, close each
          photo region&apos;s full bounding box with a 2-tile safety margin, and
          zero the 1-bit mask inside that rectangle so the entire photograph
          stays smooth in <code className="text-[#f4f4f5]">Bg</code>.
        </p>

        <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 pt-2">
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-orig.png"
              alt="Original 4.75 MB scanned contract with color portrait, red stamp, and blue signature"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-[11px] text-[#a1a1aa] font-mono">
              1. Input · 4.75 MB
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-mask.png"
              alt="1-bit CCITT Group 4 mask cleanly excluding the embedded portrait region"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-[11px] text-[#f5702e] font-mono">
              2. 1-bit G4 Mask · 24 KB (photo cleanly excluded)
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-bg.png"
              alt="Background JPEG layer holding smooth paper and color portrait"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-[11px] text-[#a1a1aa] font-mono">
              3. Smooth Bg Layer (preserves color photo)
            </figcaption>
          </figure>
          <figure className="rounded-xl border border-[#27272d] bg-[#161619] p-2.5 space-y-2">
            <img
              src="/engineering/mrc-final.png"
              alt="Final 66.4 KB MRC PDF rendered in PDFium"
              className="w-full rounded border border-[#27272d]"
            />
            <figcaption className="text-[11px] text-[#34d399] font-mono">
              4. Output · 66.4 KB (-98.60%, CER_delta 0.0007)
            </figcaption>
          </figure>
        </div>

        <p className="text-sm text-[#a1a1aa]">
          Measured with Apple Vision{" "}
          <code className="text-[#f4f4f5]">VNRecognizeTextRequest</code>{" "}
          (accurate mode, language correction disabled), the 71.6x compressed
          contract had a character edit distance of 1 out of 1,520 characters (
          <code className="text-[#f4f4f5]">CER_delta = 0.0007</code>, nearly 30x
          below the 0.02 degradation threshold identified in the 2026 IEEE
          Access Barlume study).
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[#f4f4f5]">
          4. Microsoft Word&apos;s shared /FontFile2 union subsetting trick
        </h2>
        <p className="text-[#d4d4d8]">
          On real corporate PDFs from SafeDocs (like{" "}
          <code className="text-[#f4f4f5]">cc-2023-2023006.pdf</code>), image
          compression alone stopped at 27.2% savings because 70% of the file was
          two embedded TrueType font streams. Inspecting the object graph showed
          why naive font subsetters fail on Microsoft Word PDFs: Word emits{" "}
          <strong className="text-[#f4f4f5]">
            two separate font dictionaries pointing to the exact same indirect{" "}
            <code className="text-[#f4f4f5]">/FontFile2</code> stream
          </strong>
          : one <code className="text-[#f4f4f5]">/Type0</code> (
          <code className="text-[#f4f4f5]">/CIDFontType2</code>) dictionary for
          complex Unicode text, and one Simple{" "}
          <code className="text-[#f4f4f5]">/TrueType</code> (
          <code className="text-[#f4f4f5]">/WinAnsiEncoding</code>) dictionary
          for basic Latin.
        </p>
        <p className="text-[#d4d4d8]">
          If you subset the stream for only the Type0 dictionary, you delete
          glyphs referenced by the WinAnsi dictionary and turn headings into
          tofu boxes. Our solution in{" "}
          <code className="text-[#f4f4f5]">src/font_opt.rs</code> groups all
          font dictionaries by their target{" "}
          <code className="text-[#f4f4f5]">/FontFile2</code> object ID, computes
          the union of every glyph ID referenced across every consumer
          (resolving both 2-byte CID strings and WinAnsi +{" "}
          <code className="text-[#f4f4f5]">/Differences</code> AGL glyph names),
          subsets once via <code className="text-[#f4f4f5]">subsetter</code>{" "}
          (Apache-2.0), updates{" "}
          <code className="text-[#f4f4f5]">/CIDToGIDMap</code> for the Type0
          consumers, and synthesizes a minimal Format-4 Unicode{" "}
          <code className="text-[#f4f4f5]">cmap</code> table back into the
          TrueType binary for the WinAnsi consumers. Zero bytes of page content
          streams are modified, and the pass rolls back automatically if PDFium
          reports any text extraction or SSIM regression.
        </p>
        <p className="text-sm text-[#34d399] font-mono">
          Result on cc-2023-2023006.pdf: 27.2% -&gt; 81.7% saved @ SSIM 0.999
          (beating Hyper q150&apos;s 81.5% @ SSIM 0.987).
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[#f4f4f5]">
          5. Four real bugs caught scaling from 30 to 200 PDFs
        </h2>
        <p className="text-[#d4d4d8]">
          Our 30-PDF prototype looked clean until we scaled to 200 real files:
        </p>
        <ol className="list-decimal pl-5 space-y-2.5 text-[#d4d4d8]">
          <li>
            <strong className="text-[#f4f4f5]">
              Infinite loop on binary inline images (
              <code className="text-[#f4f4f5]">BI..ID..EI</code>):
            </strong>{" "}
            two GovDocs PDFs hung for 45 seconds inside our content-stream
            tokenizer because raw image bytes contained stray{" "}
            <code className="text-[#f4f4f5]">)</code>,{" "}
            <code className="text-[#f4f4f5]">&#123;</code>, and{" "}
            <code className="text-[#f4f4f5]">&#125;</code> delimiters that did
            not advance the cursor. Advancing 1 byte on stray delimiters dropped
            both files from 45 s timeouts to 0.68 s and 0.96 s.
          </li>
          <li>
            <strong className="text-[#f4f4f5]">
              libdeflater level 12 on 40 MB uncompressed RGB buffers:
            </strong>{" "}
            trying level 12 lossless recompression on massive scientific plots
            timed out on{" "}
            <code className="text-[#f4f4f5]">arxiv-2606.12684.pdf</code> (9.06
            MB). Switching to adaptive compression levels (level 12 under 512
            KB, level 9 under 2 MB, level 6 above) dropped it to 3.86 s and
            achieved 78.05% savings at SSIM 0.9995 (versus Hyper&apos;s 54.0%).
          </li>
          <li>
            <strong className="text-[#f4f4f5]">
              YCCK CMYK polarity inversion:
            </strong>{" "}
            Adobe APP14 YCCK JPEGs with{" "}
            <code className="text-[#f4f4f5]">/Decode [1 0 1 0 1 0 1 0]</code>{" "}
            decoded cleanly, but non-inverted YCCK streams without{" "}
            <code className="text-[#f4f4f5]">/Decode</code> inverted white paper
            to black in{" "}
            <code className="text-[#f4f4f5]">cc-2023-2023020.pdf</code> (SSIM
            0.66). Removing the unsafe fallback restored 0 / 600 visual
            regressions.
          </li>
          <li>
            <strong className="text-[#f4f4f5]">
              PDFium AcroForm flattening blanks field values:
            </strong>{" "}
            during our form-filling spike,{" "}
            <code className="text-[#f4f4f5]">set_value</code> wrote{" "}
            <code className="text-[#f4f4f5]">/V</code> visibly, but calling{" "}
            <code className="text-[#f4f4f5]">page.flatten()</code> erased the
            field to blank white because{" "}
            <code className="text-[#f4f4f5]">/AP /N</code> appearance streams
            were not regenerated. We kept form inspection read-only in v0.1 and
            deferred writing forms to v1.1 with proper appearance stream
            generation.
          </li>
        </ol>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[#f4f4f5]">
          6. Honest limitations (where Hyper Compress still beats v0.1)
        </h2>
        <p className="text-[#d4d4d8]">
          Across the full 200-PDF corpus, Hyper Compress{" "}
          <code className="text-[#f4f4f5]">q150</code> (AGPL-3.0) still achieves
          59.72% total savings versus Resma v0.1&apos;s 55.32% balanced (and
          57.57% small, at higher median perceptual quality: SSIMULACRA2 94.59).
          Every percentage point of that 4.4% gap comes from four stream types
          that Resma v0.1 intentionally skips safely rather than risking
          corruption:
        </p>
        <ul className="list-disc pl-5 space-y-1.5 text-[#d4d4d8]">
          <li>
            JPEG2000 (<code className="text-[#f4f4f5]">/JPXDecode</code>)
            images.
          </li>
          <li>
            Non-inverted Adobe YCCK CMYK streams without{" "}
            <code className="text-[#f4f4f5]">/Decode [1 0 ...]</code>.
          </li>
          <li>
            2D Group 3 CCITT (<code className="text-[#f4f4f5]">K &gt; 0</code>)
            fax scans.
          </li>
          <li>
            CFF / Type 1 (<code className="text-[#f4f4f5]">/FontFile</code> /{" "}
            <code className="text-[#f4f4f5]">/FontFile3</code>) font subsetting.
          </li>
        </ul>
        <p className="text-[#d4d4d8]">
          All four are scoped cleanly for v0.2 under the same fail-closed
          Poppler + SSIMULACRA2 test harness.
        </p>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-semibold text-[#f4f4f5]">
          7. Reproduce every number yourself
        </h2>
        <pre>
          <code>{`git clone https://github.com/crafter-station/resmapdf
cd resmapdf
cargo build --release
./target/release/resma setup

# Download the exact 200 SHA-256 verified public PDFs and run all 600 passes
python3 bench/fetch_200.py /tmp/resma-bench/meta /tmp/resma-bench/corpus_200
python3 bench/run_200.py /tmp/resma-bench/meta /tmp/resma-bench/corpus_200 /tmp/resma-bench/out_200 bench/RESULTS_200.csv`}</code>
        </pre>
        <p className="text-sm text-[#a1a1aa]">
          Every raw row for all 600 runs is checked into{" "}
          <a
            href={`${REPO_URL}/blob/main/bench/RESULTS_200.csv`}
            target="_blank"
            rel="noreferrer"
            className="text-[#f5702e] hover:underline"
          >
            bench/RESULTS_200.csv
          </a>{" "}
          alongside the full Rust source under the MIT License.
        </p>
      </section>

      <WaitlistForm source="engineering-mrc-rdo" />
    </article>
  );
}
