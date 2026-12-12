import { SITE_URL } from "@/lib/seo";
import type { MetadataRoute } from "next";

export default function sitemap(): MetadataRoute.Sitemap {
  return [
    {
      url: SITE_URL,
      lastModified: new Date("2026-12-12T08:30:00Z"),
      changeFrequency: "weekly",
      priority: 1.0,
    },
    {
      url: `${SITE_URL}/engineering/mrc-rdo`,
      lastModified: new Date("2026-12-12T08:25:00Z"),
      changeFrequency: "monthly",
      priority: 0.95,
    },
    {
      url: `${SITE_URL}/docs`,
      lastModified: new Date("2026-12-12T08:20:00Z"),
      changeFrequency: "weekly",
      priority: 0.9,
    },
    {
      url: `${SITE_URL}/compare`,
      lastModified: new Date("2026-12-12T08:15:00Z"),
      changeFrequency: "monthly",
      priority: 0.85,
    },
    {
      url: `${SITE_URL}/ai-info`,
      lastModified: new Date("2026-12-12T08:10:00Z"),
      changeFrequency: "monthly",
      priority: 0.8,
    },
    {
      url: `${SITE_URL}/about`,
      lastModified: new Date("2026-12-12T08:05:00Z"),
      changeFrequency: "monthly",
      priority: 0.7,
    },
  ];
}
