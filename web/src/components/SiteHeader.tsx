import { REPO_URL } from "@/lib/seo";
import Link from "next/link";
import { Fragment } from "react";
import { PlateMark } from "./PlateMark";

const NAV = [
  { href: "/engineering/mrc-rdo", label: "Engineering", wide: false },
  { href: "/docs", label: "Docs", wide: false },
  { href: "/compare", label: "Compare", wide: true },
  { href: "/ai-info", label: "AI info", wide: true },
];

export function SiteHeader() {
  return (
    <header className="site-header">
      <div className="site-header__inner">
        <Link href="/" className="site-header__brand">
          <PlateMark className="site-header__mark" />
          <span>ResmaPDF</span>
        </Link>
        <nav aria-label="Primary" className="site-header__nav">
          {NAV.map((item) => (
            <Fragment key={item.href}>
              <Link
                href={item.href}
                className={
                  item.wide
                    ? "site-header__link site-header__link--wide"
                    : "site-header__link"
                }
              >
                {item.label}
              </Link>{" "}
            </Fragment>
          ))}
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            className="site-header__cta"
          >
            GitHub
          </a>
        </nav>
      </div>
    </header>
  );
}
