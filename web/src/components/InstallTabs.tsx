"use client";

import { useId, useRef, useState } from "react";
import { CopyButton } from "./CopyButton";

const INSTALL_URL = "https://resmapdf.crafter.run/install.sh";

const TABS = [
  {
    id: "curl",
    label: "macOS and Linux",
    lines: [`curl -fsSL ${INSTALL_URL}`, "| sh && resma setup"],
  },
  {
    id: "cargo",
    label: "Cargo",
    lines: [
      "cargo install --git https://github.com/crafter-station/resmapdf",
      "&& resma setup",
    ],
  },
  {
    id: "skills",
    label: "Agent skill",
    lines: ["resma skills install"],
  },
];

const joined = (lines: string[]) => lines.join(" ");

function CommandLines({ lines }: { lines: string[] }) {
  return (
    <code className="cmd">
      {lines.map((line, i) => (
        <span key={line} className="cmd__line">
          {i === 0 ? (
            <span className="cmd__prompt" aria-hidden="true">
              ${" "}
            </span>
          ) : null}
          {line}
          {i < lines.length - 1 ? " " : null}
        </span>
      ))}
    </code>
  );
}

export function InstallTabs() {
  const [active, setActive] = useState(0);
  const base = useId();
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([]);
  const current = TABS[active];

  const onKey = (e: React.KeyboardEvent) => {
    const keys: Record<string, number> = {
      ArrowRight: (active + 1) % TABS.length,
      ArrowLeft: (active - 1 + TABS.length) % TABS.length,
      Home: 0,
      End: TABS.length - 1,
    };
    const next = keys[e.key];
    if (next === undefined) return;
    e.preventDefault();
    setActive(next);
    tabRefs.current[next]?.focus();
  };

  return (
    <div className="install-tabs">
      <div className="install-tabs__bar">
        <div
          className="install-tabs__tabs"
          role="tablist"
          aria-label="Install method"
          onKeyDown={onKey}
        >
          {TABS.map((tab, i) => (
            <button
              key={tab.id}
              ref={(el) => {
                tabRefs.current[i] = el;
              }}
              id={`${base}-tab-${tab.id}`}
              type="button"
              role="tab"
              aria-selected={active === i}
              aria-controls={`${base}-panel`}
              tabIndex={active === i ? 0 : -1}
              onClick={() => setActive(i)}
              className="install-tabs__tab"
            >
              {tab.label}
            </button>
          ))}
        </div>
        <CopyButton text={joined(current.lines)} />
      </div>
      <div
        id={`${base}-panel`}
        role="tabpanel"
        aria-labelledby={`${base}-tab-${current.id}`}
        className="install-tabs__panel"
      >
        <CommandLines lines={current.lines} />
      </div>
    </div>
  );
}

export function InstallLine() {
  const lines = TABS[0].lines;
  return (
    <div className="install-line">
      <CommandLines lines={lines} />
      <div className="install-line__bar">
        <a href="/install.sh" className="install-line__view">
          View install.sh
        </a>{" "}
        <span className="install-line__note">Read it before piping to sh.</span>{" "}
        <CopyButton text={joined(lines)} />
      </div>
    </div>
  );
}
