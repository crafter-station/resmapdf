import { REPO_URL, VERSION } from "@/lib/seo";
import Link from "next/link";
import { PlateMark } from "./PlateMark";

const PRODUCT_LINKS = [
  { href: "/engineering/mrc-rdo", label: "MRC and RDO deep dive" },
  { href: "/docs", label: "CLI docs" },
  { href: "/compare", label: "Compare" },
];

const PROJECT_LINKS = [
  { href: "/ai-info", label: "AI info" },
  { href: "/about", label: "About" },
  { href: "/llms.txt", label: "llms.txt" },
];

export function SiteFooter() {
  return (
    <footer className="site-footer">
      <div className="site-footer__inner">
        <div className="site-footer__id">
          <p className="site-footer__brand">
            <PlateMark className="site-header__mark" />
            <span>ResmaPDF</span>
          </p>
          <p className="site-footer__note">
            resma v{VERSION}. MIT license. Built by{" "}
            <a href="https://www.railly.dev">Railly Hugo</a> at{" "}
            <a href="https://crafter.run">Crafter Station</a>. Companion to{" "}
            <a href="https://hoja.crafter.run">hoja</a>.
          </p>
        </div>
        <nav aria-label="Footer" className="site-footer__cols">
          <ul>
            {PRODUCT_LINKS.map((l) => (
              <li key={l.href}>
                <Link href={l.href}>{l.label}</Link>
              </li>
            ))}
          </ul>
          <ul>
            {PROJECT_LINKS.map((l) => (
              <li key={l.href}>
                {l.href.endsWith(".txt") ? (
                  <a href={l.href}>{l.label}</a>
                ) : (
                  <Link href={l.href}>{l.label}</Link>
                )}
              </li>
            ))}
            <li>
              <a href={REPO_URL}>GitHub</a>
            </li>
          </ul>
        </nav>
      </div>
    </footer>
  );
}
