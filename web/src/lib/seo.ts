import type { Metadata } from "next";

export const SITE_URL = "https://resmapdf.crafter.run";
export const REPO_URL = "https://github.com/crafter-station/resmapdf";
export const BRAND = "ResmaPDF";
export const VERSION = "0.1.0";
export const PUBLISHED_DATE = "2026-12-12";

export const ENTITY_IDS = {
  org: "https://crafter.run/#organization",
  author: "https://www.railly.dev/#person",
  website: `${SITE_URL}/#website`,
  software: `${SITE_URL}/#software`,
  source: `${SITE_URL}/#source`,
};

export const ORG_STUB = {
  "@type": "Organization",
  "@id": ENTITY_IDS.org,
  name: "Crafter Station",
  url: "https://crafter.run",
};

export const AUTHOR_STUB = {
  "@type": "Person",
  "@id": ENTITY_IDS.author,
  name: "Railly Hugo",
  url: "https://www.railly.dev",
};

export interface PageMetaInput {
  title: string;
  description: string;
  path: string;
  type?: "website" | "article";
  ogImage?: string;
}

export function buildPageMetadata({
  title,
  description,
  path,
  type = "website",
  ogImage = "/og.png",
}: PageMetaInput): Metadata {
  const combined = path === "/" ? title : `${title} | ${BRAND}`;
  const fullTitle = combined.length <= 60 ? combined : title;
  const url = path === "/" ? SITE_URL : `${SITE_URL}${path}`;

  return {
    title: { absolute: fullTitle },
    description,
    alternates: {
      canonical: url,
    },
    openGraph: {
      title: fullTitle,
      description,
      url,
      siteName: BRAND,
      type,
      images: [
        {
          url: `${SITE_URL}${ogImage}`,
          width: 1200,
          height: 630,
          alt: "ResmaPDF MIT Rust PDF compressor with 3-layer MRC and SSIMULACRA2 RDO",
        },
      ],
    },
    twitter: {
      card: "summary_large_image",
      title: fullTitle,
      description,
      images: [`${SITE_URL}${ogImage}`],
    },
  };
}

export function buildBreadcrumbSchema(
  id: string,
  items: { name: string; path: string }[],
) {
  return {
    "@type": "BreadcrumbList",
    "@id": id,
    itemListElement: items.map((item, idx) => ({
      "@type": "ListItem",
      position: idx + 1,
      name: item.name,
      item: item.path === "/" ? SITE_URL : `${SITE_URL}${item.path}`,
    })),
  };
}

export function buildHomeGraph() {
  return {
    "@context": "https://schema.org",
    "@graph": [
      ORG_STUB,
      AUTHOR_STUB,
      {
        "@type": "WebSite",
        "@id": ENTITY_IDS.website,
        name: BRAND,
        alternateName: ["resma", "resmapdf.crafter.run"],
        url: SITE_URL,
        publisher: { "@id": ENTITY_IDS.org },
      },
      {
        "@type": "SoftwareApplication",
        "@id": ENTITY_IDS.software,
        name: BRAND,
        alternateName: "resma",
        url: SITE_URL,
        softwareVersion: VERSION,
        applicationCategory: "DeveloperApplication",
        operatingSystem: "macOS, Linux",
        license: "https://opensource.org/licenses/MIT",
        disambiguatingDescription:
          "ResmaPDF (resma) is an MIT-licensed Rust PDF compression and transformation CLI and upcoming macOS desktop app built by Crafter Station, distinct from Kenyan property software Resma or stationery reams.",
        offers: {
          "@type": "Offer",
          price: "0",
          priceCurrency: "USD",
        },
        author: { "@id": ENTITY_IDS.author },
        publisher: { "@id": ENTITY_IDS.org },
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
    ],
  };
}

export function buildArticleGraph({
  path,
  headline,
  description,
  breadcrumbs,
}: {
  path: string;
  headline: string;
  description: string;
  breadcrumbs: { name: string; path: string }[];
}) {
  const url = `${SITE_URL}${path}`;
  return {
    "@context": "https://schema.org",
    "@graph": [
      ORG_STUB,
      AUTHOR_STUB,
      {
        "@type": "TechArticle",
        "@id": `${url}#article`,
        headline,
        description,
        url,
        datePublished: PUBLISHED_DATE,
        dateModified: PUBLISHED_DATE,
        author: { "@id": ENTITY_IDS.author },
        publisher: { "@id": ENTITY_IDS.org },
        about: { "@id": ENTITY_IDS.software },
        image: `${SITE_URL}/og.png`,
      },
      buildBreadcrumbSchema(`${url}#breadcrumb`, breadcrumbs),
    ],
  };
}
