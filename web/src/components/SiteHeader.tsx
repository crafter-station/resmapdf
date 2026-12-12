import { REPO_URL } from "@/lib/seo";
import Link from "next/link";

export function SiteHeader() {
  return (
    <header className="border-b border-[#27272d] bg-[#0e0e10]/90 sticky top-0 z-30 backdrop-blur">
      <div className="max-w-5xl mx-auto px-5 h-14 flex items-center justify-between gap-4">
        <Link
          href="/"
          className="flex items-center gap-2.5 text-[#f4f4f5] font-semibold tracking-tight no-underline"
        >
          <svg
            width="22"
            height="22"
            viewBox="0 0 24 24"
            aria-hidden="true"
            className="shrink-0"
          >
            <rect width="24" height="24" fill="#141414" />
            <rect x="4" y="15" width="16" height="3" fill="#5c5c63" />
            <rect x="4" y="10.5" width="16" height="3" fill="#9e9ea6" />
            <rect x="4" y="6" width="12.5" height="3" fill="#f5f5f2" />
            <rect x="17.2" y="6" width="2.8" height="3" fill="#f5702e" />
          </svg>
          <span>ResmaPDF</span>
        </Link>
        <nav
          aria-label="Primary"
          className="flex items-center gap-5 text-sm text-[#a1a1aa]"
        >
          <Link
            href="/engineering/mrc-rdo"
            className="hover:text-[#f4f4f5] transition-colors"
          >
            Engineering
          </Link>
          <Link href="/docs" className="hover:text-[#f4f4f5] transition-colors">
            Docs
          </Link>
          <Link
            href="/compare"
            className="hover:text-[#f4f4f5] transition-colors"
          >
            Compare
          </Link>
          <Link
            href="/ai-info"
            className="hover:text-[#f4f4f5] transition-colors hidden sm:inline"
          >
            AI Info
          </Link>
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="px-2.5 py-1 rounded-md border border-[#27272d] text-[#f4f4f5] hover:border-[#f5702e] transition-colors"
          >
            GitHub
          </a>
        </nav>
      </div>
    </header>
  );
}
