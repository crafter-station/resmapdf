import { SiteFooter } from "@/components/SiteFooter";
import { SiteHeader } from "@/components/SiteHeader";
import { BRAND, SITE_URL } from "@/lib/seo";
import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  metadataBase: new URL(SITE_URL),
  title: {
    default: "ResmaPDF: MIT Rust PDF Compressor & Agent CLI",
    template: `%s | ${BRAND}`,
  },
  description:
    "Compress PDFs to an exact byte budget with proof. MIT-licensed Rust CLI featuring 3-layer MRC, TrueType union subsetting, and SSIMULACRA2 RDO.",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body className="min-h-screen flex flex-col">
        <SiteHeader />
        <main className="flex-1">{children}</main>
        <SiteFooter />
      </body>
    </html>
  );
}
