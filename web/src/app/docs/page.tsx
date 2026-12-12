import {
  AUTHOR_STUB,
  ENTITY_IDS,
  ORG_STUB,
  SITE_URL,
  buildBreadcrumbSchema,
  buildPageMetadata,
} from "@/lib/seo";

export const metadata = buildPageMetadata({
  title: "CLI Reference & Agent Primitives",
  description:
    "Complete CLI reference for ResmaPDF (resma): inspect, compress --target, merge, pages, strip, img2pdf, sheet, verify, skills, and exit codes.",
  path: "/docs",
});

export default function DocsPage() {
  const graph = {
    "@context": "https://schema.org",
    "@graph": [
      ORG_STUB,
      AUTHOR_STUB,
      {
        "@type": "TechArticle",
        "@id": `${SITE_URL}/docs#article`,
        headline: "ResmaPDF CLI Reference and Agent Primitives",
        url: `${SITE_URL}/docs`,
        author: { "@id": ENTITY_IDS.author },
        publisher: { "@id": ENTITY_IDS.org },
        about: { "@id": ENTITY_IDS.software },
      },
      buildBreadcrumbSchema(`${SITE_URL}/docs#breadcrumb`, [
        { name: "Home", path: "/" },
        { name: "Docs", path: "/docs" },
      ]),
    ],
  };

  return (
    <div className="max-w-4xl mx-auto px-5 py-14 space-y-12">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />

      <header className="space-y-3">
        <h1 className="text-3xl sm:text-4xl font-bold text-[#f4f4f5] tracking-tight">
          CLI Reference &amp; Agent Primitives
        </h1>
        <p className="text-[#a1a1aa] max-w-2xl">
          Every write command is atomic (temp file, sync_all, rename), never
          overwrites inputs without{" "}
          <code className="text-[#f4f4f5]">--in-place</code>, and returns
          structured JSON with input and output SHA-256 hashes.
        </p>
      </header>

      <section className="space-y-3">
        <h2 className="text-xl font-semibold text-[#f4f4f5]">Commands</h2>
        <div className="overflow-x-auto rounded-xl border border-[#27272d] bg-[#161619]">
          <table>
            <thead>
              <tr>
                <th>Command</th>
                <th>Purpose</th>
                <th>Key Flags</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma setup</td>
                <td>Download pinned Apache-2.0 PDFium shared library once.</td>
                <td className="font-mono text-xs text-[#a1a1aa]">--status</td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma inspect</td>
                <td>
                  Byte breakdown by category, scan detection, fonts, and
                  AcroForm fields.
                </td>
                <td className="font-mono text-xs text-[#a1a1aa]">--json</td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma compress</td>
                <td>
                  PDF optimizer with CTM on-page DPI, 3-layer MRC, TrueType
                  union subsetting, and SSIMULACRA2 scoring. Default checks
                  sample up to 6 pages; pass --verify-all to check every page.
                </td>
                <td className="font-mono text-xs text-[#a1a1aa]">
                  --target 2MB, --preset lossless|high|balanced|small,
                  --dry-run, --receipt, --no-mrc, --no-fonts, --verify-all
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma verify</td>
                <td>
                  CI and agent assertions on size, page count, text presence,
                  SSIM, and SSIMULACRA2.
                </td>
                <td className="font-mono text-xs text-[#a1a1aa]">
                  --max-size, --pages, --against, --min-ssim, --min-ssimulacra2,
                  --text-present, --text-absent
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma sheet</td>
                <td>
                  Render a low-token numbered PNG contact sheet for visual
                  verification.
                </td>
                <td className="font-mono text-xs text-[#a1a1aa]">
                  --select, --cols, --cell-width
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma merge</td>
                <td>Concatenate multiple PDFs deterministically.</td>
                <td className="font-mono text-xs text-[#a1a1aa]">
                  -o, --receipt
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma pages</td>
                <td>
                  Select, reorder, reverse, or rotate pages with grammar{" "}
                  <code>1-3,7,-1</code>.
                </td>
                <td className="font-mono text-xs text-[#a1a1aa]">
                  --select, --rotate 90|180|270
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma strip</td>
                <td>
                  Strip XMP metadata, Info dict, PieceInfo, and PageLabels.
                </td>
                <td className="font-mono text-xs text-[#a1a1aa]">
                  -o, --in-place
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma img2pdf</td>
                <td>Pack JPEG/PNG images into a clean deterministic PDF.</td>
                <td className="font-mono text-xs text-[#a1a1aa]">-o</td>
              </tr>
              <tr>
                <td className="font-mono text-[#f4f4f5]">resma skills</td>
                <td>List, print, or install embedded coding-agent skills.</td>
                <td className="font-mono text-xs text-[#a1a1aa]">
                  list | get core | install
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <section className="space-y-3">
        <h2 className="text-xl font-semibold text-[#f4f4f5]">
          Deterministic Exit Codes
        </h2>
        <div className="overflow-x-auto rounded-xl border border-[#27272d] bg-[#161619]">
          <table>
            <thead>
              <tr>
                <th>Code</th>
                <th>Meaning</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td className="font-mono text-[#34d399]">0</td>
                <td>Success (all assertions passed).</td>
              </tr>
              <tr>
                <td className="font-mono text-[#f5702e]">1</td>
                <td>Verification assertion failed.</td>
              </tr>
              <tr>
                <td className="font-mono text-red-400">2</td>
                <td>
                  Invalid input, malformed xref, 0-byte file, or output path
                  aliasing input without <code>--in-place</code>.
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#f5702e]">3</td>
                <td>
                  Target byte budget unreachable under quality floor (receipt
                  reports honest minimum achievable size).
                </td>
              </tr>
              <tr>
                <td className="font-mono text-[#a1a1aa]">4</td>
                <td>
                  Encrypted or digitally signed PDF refused without explicit
                  override.
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <section className="space-y-3">
        <h2 className="text-xl font-semibold text-[#f4f4f5]">
          Pairing with hoja
        </h2>
        <p className="text-sm text-[#a1a1aa]">
          <a
            href="https://hoja.crafter.run"
            className="text-[#f4f4f5] underline"
          >
            hoja
          </a>{" "}
          is strictly read and annotate;{" "}
          <code className="text-[#f4f4f5]">resma</code> transforms and proves.
          Agents can compress a file with{" "}
          <code className="text-[#f4f4f5]">resma</code> and hand the verified
          output straight to a human in{" "}
          <code className="text-[#f4f4f5]">hoja</code>:
        </p>
        <pre>
          <code>{`resma compress filing.pdf -o filing-2mb.pdf --target 2MB --receipt r.json
hoja ctl open filing-2mb.pdf`}</code>
        </pre>
      </section>
    </div>
  );
}
