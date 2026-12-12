import { REPO_URL } from "@/lib/seo";
import Link from "next/link";

export function SiteFooter() {
  return (
    <footer className="border-t border-[#27272d] mt-20">
      <div className="max-w-5xl mx-auto px-5 py-10 flex flex-col sm:flex-row justify-between gap-6 text-sm text-[#a1a1aa]">
        <div className="space-y-2">
          <p className="text-[#f4f4f5] font-medium">
            ResmaPDF by{" "}
            <a
              href="https://crafter.run"
              className="underline decoration-[#27272d] hover:decoration-[#f5702e]"
            >
              Crafter Station
            </a>
          </p>
          <p className="text-xs text-[#71717a]">
            Built by{" "}
            <a
              href="https://www.railly.dev"
              className="hover:text-[#f4f4f5] underline"
            >
              Railly Hugo
            </a>
            {" · "}
            MIT License · Companion to{" "}
            <a
              href="https://hoja.crafter.run"
              className="hover:text-[#f4f4f5] underline"
            >
              hoja
            </a>
          </p>
        </div>
        <div className="flex flex-wrap gap-x-5 gap-y-2 text-xs">
          <Link href="/engineering/mrc-rdo" className="hover:text-[#f4f4f5]">
            MRC &amp; RDO Deep Dive
          </Link>
          <Link href="/docs" className="hover:text-[#f4f4f5]">
            CLI Docs
          </Link>
          <Link href="/compare" className="hover:text-[#f4f4f5]">
            Compare
          </Link>
          <Link href="/ai-info" className="hover:text-[#f4f4f5]">
            AI Info
          </Link>
          <Link href="/about" className="hover:text-[#f4f4f5]">
            About
          </Link>
          <a href="/llms.txt" className="hover:text-[#f4f4f5]">
            llms.txt
          </a>
          <a href={REPO_URL} className="hover:text-[#f4f4f5]">
            GitHub
          </a>
        </div>
      </div>
    </footer>
  );
}
