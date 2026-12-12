import {
  AUTHOR_STUB,
  ENTITY_IDS,
  ORG_STUB,
  REPO_URL,
  SITE_URL,
  buildBreadcrumbSchema,
  buildPageMetadata,
} from "@/lib/seo";
import Link from "next/link";

export const metadata = buildPageMetadata({
  title: "About ResmaPDF",
  description:
    "About ResmaPDF, an MIT-licensed Rust PDF toolkit built by Railly Hugo at Crafter Station as the transformation companion to hoja.",
  path: "/about",
});

export default function AboutPage() {
  const graph = {
    "@context": "https://schema.org",
    "@graph": [
      ORG_STUB,
      AUTHOR_STUB,
      {
        "@type": "AboutPage",
        "@id": `${SITE_URL}/about#page`,
        name: "About ResmaPDF",
        url: `${SITE_URL}/about`,
        about: { "@id": ENTITY_IDS.software },
      },
      {
        "@type": "SoftwareSourceCode",
        "@id": ENTITY_IDS.source,
        name: "crafter-station/resmapdf",
        codeRepository: REPO_URL,
        programmingLanguage: "Rust",
        license: "https://opensource.org/licenses/MIT",
        author: { "@id": ENTITY_IDS.author },
        publisher: { "@id": ENTITY_IDS.org },
      },
      buildBreadcrumbSchema(`${SITE_URL}/about#breadcrumb`, [
        { name: "Home", path: "/" },
        { name: "About", path: "/about" },
      ]),
    ],
  };

  return (
    <div className="max-w-3xl mx-auto px-5 py-14 space-y-8">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(graph) }}
      />

      <header className="space-y-3">
        <h1 className="text-3xl font-bold text-[#f4f4f5] tracking-tight">
          About ResmaPDF
        </h1>
        <p className="text-[#a1a1aa]">
          ResmaPDF (<code className="text-[#f4f4f5]">resma</code>, Spanish for a
          ream of paper) is the local PDF transformation and compression sibling
          of{" "}
          <a
            href="https://hoja.crafter.run"
            className="text-[#f4f4f5] underline"
          >
            hoja
          </a>
          .
        </p>
      </header>

      <section className="space-y-3 text-sm text-[#d4d4d8]">
        <p>
          Built in Rust by{" "}
          <a href="https://www.railly.dev" className="text-[#f4f4f5] underline">
            Railly Hugo
          </a>{" "}
          at{" "}
          <a href="https://crafter.run" className="text-[#f4f4f5] underline">
            Crafter Station
          </a>
          , ResmaPDF exists to solve two gaps at once: normal users hitting
          arbitrary 2 MB to 10 MB upload caps without uploading sensitive files
          to web tools, and coding agents needing a single deterministic static
          binary instead of fragile Python scripts and AGPL libraries.
        </p>
        <p>
          The CLI core is licensed under MIT with zero GPL or AGPL dependencies
          (vendored Apache-2.0 qpdf, Apache-2.0 PDFium, pure-Rust JPEG encoder,
          MIT CCITT Group 4 fax encoder, Apache-2.0 TrueType subsetter, and
          BSD-2-Clause SSIMULACRA2).
        </p>
        <p>
          Explore the{" "}
          <Link
            href="/engineering/mrc-rdo"
            className="text-[#f5702e] hover:underline"
          >
            200-PDF engineering writeup
          </Link>
          , inspect the{" "}
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="text-[#f5702e] hover:underline"
          >
            GitHub repository
          </a>
          , or read the{" "}
          <Link href="/docs" className="text-[#f5702e] hover:underline">
            CLI reference
          </Link>
          .
        </p>
      </section>
    </div>
  );
}
