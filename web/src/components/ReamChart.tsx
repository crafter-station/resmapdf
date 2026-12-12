"use client";

import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useEffect, useRef } from "react";
import { REAM_IN, REAM_OUT } from "./ream-data";

interface Ream {
  id: string;
  name: string;
  detail: string;
  license: string;
  remain: number;
  saved: string;
  grew: number | null;
  hero?: boolean;
  input?: boolean;
}

const REAMS: Ream[] = [
  {
    id: "input",
    name: "Input",
    detail: "200 public PDFs",
    license: "SHA-256 verified",
    remain: 1,
    saved: "0%",
    grew: null,
    input: true,
  },
  {
    id: "balanced",
    name: "resma",
    detail: "--preset balanced",
    license: "MIT",
    remain: 0.4468,
    saved: "55.32%",
    grew: 0,
    hero: true,
  },
  {
    id: "hyper",
    name: "Hyper Compress",
    detail: "q150",
    license: "AGPL-3.0",
    remain: 0.4028,
    saved: "59.72%",
    grew: 0,
  },
  {
    id: "gs150",
    name: "Ghostscript",
    detail: "q150",
    license: "AGPL-3.0",
    remain: 0.5451,
    saved: "45.49%",
    grew: 59,
  },
  {
    id: "lossless",
    name: "resma",
    detail: "--preset lossless",
    license: "MIT",
    remain: 0.8165,
    saved: "18.35%",
    grew: 0,
  },
  {
    id: "hyperll",
    name: "Hyper Compress",
    detail: "lossless",
    license: "AGPL-3.0",
    remain: 0.8006,
    saved: "19.94%",
    grew: 0,
  },
  {
    id: "gsll",
    name: "Ghostscript",
    detail: "lossless",
    license: "AGPL-3.0",
    remain: 0.8539,
    saved: "14.61%",
    grew: 77,
  },
  {
    id: "qpdf",
    name: "qpdf",
    detail: "lossless",
    license: "Apache-2.0",
    remain: 0.9068,
    saved: "9.32%",
    grew: 2,
  },
];

function growthTabs(grew: number | null) {
  if (!grew) return null;
  return Array.from({ length: grew }, (_, i) => (
    <span
      // biome-ignore lint/suspicious/noArrayIndexKey: count only
      key={i}
      className="ream__grew"
      style={{ "--g": (i + 0.5) / grew } as React.CSSProperties}
    />
  ));
}

export function ReamChart({ children }: { children?: React.ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const pinRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    gsap.registerPlugin(ScrollTrigger);
    const el = ref.current;
    const pinEl = pinRef.current;
    if (!el || !pinEl) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      el.style.setProperty("--t-press", "1");
      return;
    }
    let last = "";
    const write = (p: number) => {
      const v = p.toFixed(3);
      if (v !== last) {
        last = v;
        el.style.setProperty("--t-press", v);
      }
    };
    const mm = gsap.matchMedia();
    mm.add("(min-width: 821px) and (min-height: 760px)", () => {
      const st = ScrollTrigger.create({
        trigger: pinEl,
        start: "top top+=56",
        end: "+=110%",
        pin: true,
        onUpdate: (self) => write(self.progress),
        onRefresh: (self) => write(self.progress),
      });
      return () => st.kill();
    });
    mm.add("(max-width: 820px), (max-height: 759px)", () => {
      const st = ScrollTrigger.create({
        trigger: el,
        start: "top 80%",
        end: "bottom 45%",
        onUpdate: (self) => write(self.progress),
        onRefresh: (self) => write(self.progress),
      });
      return () => st.kill();
    });
    return () => mm.revert();
  }, []);

  return (
    <div ref={pinRef} className="reams-pin">
      {children}
      <div ref={ref} className="reams">
        <ul className="reams__list">
          {REAMS.map((r) => (
            <li
              key={r.id}
              className={`ream${r.hero ? " ream--hero" : ""}${r.input ? " ream--input" : ""}`}
              style={{ "--remain": r.remain } as React.CSSProperties}
            >
              <div className="ream__well">
                <div className="ream__stack">
                  {r.hero &&
                    REAM_IN.map((a, i) => (
                      <span
                        // biome-ignore lint/suspicious/noArrayIndexKey: fixed benchmark order
                        key={i}
                        className="ream__file"
                        style={
                          {
                            "--a": a,
                            "--b": REAM_OUT[i],
                          } as React.CSSProperties
                        }
                      />
                    ))}
                  {growthTabs(r.grew)}
                </div>
              </div>
              <div className="ream__label">
                <span className="ream__name">{r.name}</span>{" "}
                <span className="ream__detail">{r.detail}</span>{" "}
                <span className="ream__license">{r.license}</span>{" "}
                <span className="ream__saved">
                  {r.input ? "257.3 MB" : r.saved}
                </span>{" "}
                <span className="ream__unit">{r.input ? "in" : "saved"}</span>{" "}
                <span
                  className={`ream__grown${r.grew ? " ream__grown--bad" : ""}`}
                >
                  {r.grew === null
                    ? "200 files"
                    : r.grew === 0
                      ? "0 files grew"
                      : `${r.grew} of 200 grew`}
                </span>
              </div>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}
