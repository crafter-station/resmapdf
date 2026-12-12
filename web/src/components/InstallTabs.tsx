"use client";

import { useState } from "react";

const TABS = [
  {
    id: "curl",
    label: "macOS / Linux",
    cmd: "curl -fsSL https://resmapdf.crafter.run/install.sh | sh && resma setup",
  },
  {
    id: "cargo",
    label: "Cargo (Source)",
    cmd: "cargo install --git https://github.com/crafter-station/resmapdf && resma setup",
  },
  {
    id: "skills",
    label: "Agent Skill",
    cmd: "resma skills install",
  },
];

export function InstallTabs() {
  const [active, setActive] = useState(TABS[0].id);
  const [copied, setCopied] = useState(false);

  const current = TABS.find((t) => t.id === active) ?? TABS[0];

  async function copyCmd() {
    try {
      await navigator.clipboard.writeText(current.cmd);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  }

  return (
    <div className="rounded-xl border border-[#27272d] bg-[#161619] overflow-hidden">
      <div className="flex items-center justify-between border-b border-[#27272d] px-3 py-2 gap-2">
        <div className="flex items-center gap-1.5">
          {TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              onClick={() => setActive(tab.id)}
              className={`px-2.5 py-1 rounded text-xs font-medium transition-colors cursor-pointer ${
                active === tab.id
                  ? "bg-[#27272d] text-[#f4f4f5]"
                  : "text-[#a1a1aa] hover:text-[#f4f4f5]"
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
        <button
          type="button"
          onClick={copyCmd}
          className="px-2.5 py-1 rounded text-xs border border-[#27272d] text-[#a1a1aa] hover:text-[#f4f4f5] hover:border-[#f5702e] transition-colors cursor-pointer"
        >
          {copied ? "Copied" : "Copy"}
        </button>
      </div>
      <div className="px-4 py-3.5 overflow-x-auto">
        <code className="text-xs sm:text-sm text-[#f4f4f5] whitespace-nowrap">
          {current.cmd}
        </code>
      </div>
    </div>
  );
}
