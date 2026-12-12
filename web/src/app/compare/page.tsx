import {
  AUTHOR_STUB,
  ENTITY_IDS,
  ORG_STUB,
  PUBLISHED_DATE,
  SITE_URL,
  buildBreadcrumbSchema,
  buildPageMetadata,
} from "@/lib/seo";
import Link from "next/link";

export const metadata = buildPageMetadata({
  title: "ResmaPDF vs Preview, Ghostscript, qpdf & Hyper",
  description:
    "Sourced comparison of ResmaPDF against Apple Preview, Ghostscript, qpdf, Kibo, and Hyper Compress on license, 200-PDF savings, safety, and agent support.",
  path: "/compare",
});

const SOURCES = [
  {
    tool: "ResmaPDF (resma v0.1.0)",
    license: "MIT (0 GPL/AGPL)",
    saved200: "55.32% balanced / 18.35% lossless",
    grew: "0 / 597 processed (+3 signed skips)",
    targetRdo: "Yes (--target cap when reachable)",
    mrc3: "Yes (picture-excluding CCITT G4)",
    agentCli: "Yes (JSON receipts, verify, sheet, skills)",
    sourceUrl: "https://github.com/crafter-station/resmapdf",
    verifiedAt: PUBLISHED_DATE,
  },
  {
    tool: "Hyper Compress (BentoPDF)",
    license: "AGPL-3.0 / Commercial",
    saved200: "59.72% q150 / 19.94% lossless",
    grew: "0 / 200",
    targetRdo: "No (fixed quality tiers)",
    mrc3: "No",
    agentCli: "CLI without --target RDO or skills",
    sourceUrl: "https://hyper.bentopdf.com/docs/benchmarks",
    verifiedAt: PUBLISHED_DATE,
  },
  {
    tool: "Ghostscript (gs)",
    license: "AGPL-3.0 / Commercial",
    saved200: "45.49% q150 / 14.61% lossless",
    grew: "59 / 200 (q150), 77 / 200 (lossless)",
    targetRdo: "No",
    mrc3: "No",
    agentCli: "Legacy flags, no JSON receipts",
    sourceUrl: "https://ghostscript.com/licensing/index.html",
    verifiedAt: PUBLISHED_DATE,
  },
  {
    tool: "qpdf",
    license: "Apache-2.0",
    saved200: "9.32% lossless",
    grew: "2 / 200",
    targetRdo: "No (structural only)",
    mrc3: "No",
    agentCli: "Structural CLI",
    sourceUrl: "https://github.com/qpdf/qpdf",
    verifiedAt: PUBLISHED_DATE,
  },
  {
    tool: "Apple Preview / Quartz",
    license: "Proprietary (macOS)",
    saved200: "13.55% (30-PDF subset)",
    grew: "16 / 30 + 1 SIGSEGV crash",
    targetRdo: "No",
    mrc3: "No",
    agentCli: "No",
    sourceUrl:
      "https://support.apple.com/guide/preview/compress-a-pdf-prvw1509/mac",
    verifiedAt: PUBLISHED_DATE,
  },
  {
    tool: "Kibo (v0.1.0)",
    license: "MIT (Electron 149.8 MB DMG)",
    saved200: "Not benchmarked (8-bit sharp image pass)",
    grew: "Unverified",
    targetRdo: "No",
    mrc3: "No",
    agentCli: "No CLI (unsigned Electron GUI)",
    sourceUrl: "https://github.com/SebastianUrdaneguiBisalaya/kibo",
    verifiedAt: PUBLISHED_DATE,
  },
];

export default function ComparePage() {
  const graph = {
    "@context": "https://schema.org",
    "@graph": [
      ORG_STUB,
      AUTHOR_STUB,
      {
        "@type": "WebPage",
        "@id": `${SITE_URL}/compare#page`,
        name: "ResmaPDF Competitor Comparison",
        url: `${SITE_URL}/compare`,
        dateModified: PUBLISHED_DATE,
        about: { "@id": ENTITY_IDS.software },
      },
      buildBreadcrumbSchema(`${SITE_URL}/compare#breadcrumb`, [
        { name: "Home", path: "/" },
        { name: "Compare", path: "/compare" },
      ]),
    ],
  };

  return (
    <div className="max-w-5xl mx-auto px-5 py-14 space-y-10">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />

      <header className="space-y-3">
        <h1 className="text-3xl sm:text-4xl font-bold text-[#f4f4f5] tracking-tight">
          How ResmaPDF compares
        </h1>
        <p className="text-[#a1a1aa] max-w-2xl">
          Every claim below is verified on {PUBLISHED_DATE} from published
          repositories, licenses, and reproducible runs on the same 200 public
          PDFs. See{" "}
          <Link
            href="/engineering/mrc-rdo"
            className="text-[#f5702e] hover:underline"
          >
            the full benchmark methodology
          </Link>
          .
        </p>
      </header>

      <div className="overflow-x-auto rounded-xl border border-[#27272d] bg-[#161619]">
        <table>
          <thead>
            <tr>
              <th>Tool</th>
              <th>License</th>
              <th>200-PDF Savings</th>
              <th>Files Grown</th>
              <th>Exact --target RDO</th>
              <th>3-Layer MRC</th>
              <th>Source</th>
            </tr>
          </thead>
          <tbody>
            {SOURCES.map((row) => (
              <tr key={row.tool}>
                <td className="font-medium text-[#f4f4f5]">{row.tool}</td>
                <td className="text-xs text-[#a1a1aa]">{row.license}</td>
                <td className="font-mono text-xs">{row.saved200}</td>
                <td className="font-mono text-xs">{row.grew}</td>
                <td className="text-xs">{row.targetRdo}</td>
                <td className="text-xs">{row.mrc3}</td>
                <td className="text-xs">
                  <a
                    href={row.sourceUrl}
                    target="_blank"
                    rel="noreferrer"
                    className="text-[#f5702e] hover:underline"
                  >
                    Source ({row.verifiedAt})
                  </a>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <section className="space-y-3 text-sm text-[#a1a1aa]">
        <h2 className="text-lg font-semibold text-[#f4f4f5]">
          Choosing honestly between ResmaPDF and alternatives
        </h2>
        <p>
          Choose <strong className="text-[#f4f4f5]">ResmaPDF</strong> when you
          need permissive MIT licensing (no AGPL exposure), size-cap compression
          (<code className="text-[#f4f4f5]">--target 2MB</code>, staying at or
          below the cap when reachable), picture-excluding 3-layer MRC for
          scanned contracts, deterministic JSON receipts, or an agent-native
          verification loop.
        </p>
        <p>
          Choose <strong className="text-[#f4f4f5]">Hyper Compress</strong> if
          AGPL-3.0 or a commercial license fits your project and you need
          JPEG2000 (<code className="text-[#f4f4f5]">/JPXDecode</code>) or CFF
          Type 1 font subsetting today (planned for ResmaPDF v0.2). Choose{" "}
          <strong className="text-[#f4f4f5]">qpdf</strong> if you only want pure
          structural repair or encryption without image re-encoding.
        </p>
      </section>
    </div>
  );
}
