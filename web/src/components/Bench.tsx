"use client";

import { REPO_URL } from "@/lib/seo";
import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import Link from "next/link";
import { useEffect, useRef, useState } from "react";
import { InstallLine } from "./InstallTabs";
import { RegMark } from "./RegMark";
import {
  type BenchState,
  LOUPE_PATH,
  benchState,
  flatState,
  headerFade,
  laneFade,
  mobileProgress,
} from "./bench-timeline";

const ZOOM = 2.6;
const PHASES = ["Input", "Separation", "Press proof", "Loupe"] as const;
const NARROW = "(max-width: 820px)";

export function Bench() {
  const sectionRef = useRef<HTMLElement>(null);
  const laneRef = useRef<HTMLDivElement>(null);
  const stageRef = useRef<HTMLDivElement>(null);
  const sheetRef = useRef<HTMLDivElement>(null);
  const loupeRef = useRef<HTMLDivElement>(null);
  const placeRef = useRef<(() => void) | null>(null);
  const [phase, setPhase] = useState(0);
  const [hiRes, setHiRes] = useState(false);
  const [loupeT, setLoupeT] = useState(0);
  const loupePos = useRef({ x: 0.3, y: 0.5 });
  const dragging = useRef(false);

  useEffect(() => {
    gsap.registerPlugin(ScrollTrigger);
    const section = sectionRef.current;
    const lane = laneRef.current;
    const stage = stageRef.current;
    const sheet = sheetRef.current;
    const loupe = loupeRef.current;
    if (!section || !lane || !stage || !sheet || !loupe) return;

    const reduceMq = window.matchMedia("(prefers-reduced-motion: reduce)");
    const narrowMq = window.matchMedia(NARROW);
    const fadeEls = Array.from(
      section.querySelectorAll<HTMLElement>(".beat__body > *"),
    );
    const laneEls = new Set(
      Array.from(lane.querySelectorAll<HTMLElement>(".beat__body > *")),
    );
    const fadeCache = new Map<HTMLElement, string>();
    let lastPhase = -1;
    let lastKey = "";
    let lastP = 0;
    let hiResRequested = false;
    let sheetW = sheet.offsetWidth;
    let sheetH = sheet.offsetHeight;

    const placeLoupe = () => {
      const d = loupe.offsetWidth;
      const { x, y } = loupePos.current;
      loupe.style.setProperty("--lx", `${x * 100}%`);
      loupe.style.setProperty("--ly", `${y * 100}%`);
      loupe.style.setProperty("--iw", `${sheetW * ZOOM}px`);
      loupe.style.setProperty("--ix", `${d / 2 - x * sheetW * ZOOM}px`);
      loupe.style.setProperty("--iy", `${d / 2 - y * sheetH * ZOOM}px`);
    };
    placeRef.current = placeLoupe;

    const writeState = (s: BenchState) => {
      const vals: [string, number][] = [
        ["--t-tilt", s.tilt],
        ["--t-sep", s.sep],
        ["--t-film", s.film],
        ["--t-bg", s.bg],
        ["--t-orig", s.orig],
        ["--t-labels", s.labels],
        ["--t-drop", s.drop],
        ["--t-proof", s.proof],
        ["--t-loupe", s.loupe],
      ];
      const key = vals.map(([, v]) => v.toFixed(4)).join("|");
      if (key === lastKey) return;
      lastKey = key;
      for (const [k, v] of vals) stage.style.setProperty(k, v.toFixed(4));
      stage.dataset.loupe = s.loupe > 0.5 ? "on" : "off";
    };

    const fade = () => {
      const headerBottom = 56;
      const stageBottom = narrowMq.matches
        ? stage.getBoundingClientRect().bottom
        : headerBottom;
      const tops = fadeEls.map((el) => el.getBoundingClientRect().top);
      const underStage = narrowMq.matches;
      fadeEls.forEach((el, i) => {
        const o = (
          underStage && laneEls.has(el)
            ? laneFade(tops[i], Math.max(stageBottom, headerBottom))
            : headerFade(tops[i], headerBottom)
        ).toFixed(2);
        if (fadeCache.get(el) !== o) {
          fadeCache.set(el, o);
          el.style.opacity = o;
        }
      });
    };

    const apply = (raw: number) => {
      lastP = raw;
      const s = reduceMq.matches ? flatState(raw) : benchState(raw);
      writeState(s);
      if (s.phase !== lastPhase) {
        lastPhase = s.phase;
        setPhase(s.phase);
      }
      if (!hiResRequested && raw > 0.6) {
        hiResRequested = true;
        setHiRes(true);
      }
      fade();
    };

    const mm = gsap.matchMedia();
    mm.add("(min-width: 821px)", () => {
      const st = ScrollTrigger.create({
        trigger: section,
        start: "top top",
        end: "bottom bottom",
        onUpdate: (self) => apply(self.progress),
        onRefresh: (self) => apply(self.progress),
      });
      return () => st.kill();
    });
    mm.add(NARROW, () => {
      const st = ScrollTrigger.create({
        trigger: lane,
        start: "top bottom",
        end: "bottom bottom",
        onUpdate: (self) => {
          const stuck = self.start + window.innerHeight - 56;
          apply(mobileProgress(self.scroll(), self.start, stuck, self.end));
        },
        onRefresh: (self) => {
          const stuck = self.start + window.innerHeight - 56;
          apply(mobileProgress(self.scroll(), self.start, stuck, self.end));
        },
      });
      return () => st.kill();
    });

    const ro = new ResizeObserver(() => {
      sheetW = sheet.offsetWidth;
      sheetH = sheet.offsetHeight;
      placeLoupe();
    });
    ro.observe(sheet);
    placeLoupe();

    const move = (e: PointerEvent) => {
      if (stage.dataset.loupe !== "on") return;
      if (e.pointerType !== "mouse" && !dragging.current) return;
      const r = sheet.getBoundingClientRect();
      const x = (e.clientX - r.left) / r.width;
      const y = (e.clientY - r.top) / r.height;
      if (e.pointerType === "mouse" && (x < 0 || x > 1 || y < 0 || y > 1))
        return;
      loupePos.current = {
        x: Math.min(0.97, Math.max(0.03, x)),
        y: Math.min(0.97, Math.max(0.03, y)),
      };
      placeLoupe();
    };
    const down = (e: PointerEvent) => {
      if (e.pointerType === "mouse") return;
      dragging.current = true;
      loupe.setPointerCapture(e.pointerId);
    };
    const up = () => {
      dragging.current = false;
    };
    stage.addEventListener("pointermove", move);
    loupe.addEventListener("pointerdown", down);
    window.addEventListener("pointerup", up);
    const onMq = () => {
      lastKey = "";
      apply(lastP);
    };
    reduceMq.addEventListener("change", onMq);

    return () => {
      mm.revert();
      ro.disconnect();
      stage.removeEventListener("pointermove", move);
      loupe.removeEventListener("pointerdown", down);
      window.removeEventListener("pointerup", up);
      reduceMq.removeEventListener("change", onMq);
      placeRef.current = null;
    };
  }, []);

  const onLoupeRange = (value: number) => {
    setLoupeT(value);
    const stop = LOUPE_PATH[value] ?? LOUPE_PATH[0];
    loupePos.current = { x: stop.x, y: stop.y };
    placeRef.current?.();
  };

  const weight = phase >= 2 ? "66.4 KB" : "4.75 MB";
  const region = (LOUPE_PATH[loupeT] ?? LOUPE_PATH[0]).name;

  return (
    <section ref={sectionRef} className="bench" aria-labelledby="hero-title">
      <div className="beat beat--hero">
        <div className="beat__body">
          <p className="kicker">
            <span>resma v0.1.0</span> <span aria-hidden="true">/</span>{" "}
            <span>MIT license</span> <span aria-hidden="true">/</span>{" "}
            <span>Rust CLI</span>
          </p>
          <h1 id="hero-title" className="display">
            Smaller PDFs you can <em>prove</em>.
          </h1>
          <p className="lede">
            ResmaPDF splits a scanned page into layers and compresses each one
            on its own terms. Then it renders the result and checks it against
            the original before it writes the file.
          </p>
          <div className="hero-links">
            <Link href="/engineering/mrc-rdo" className="btn btn--ink">
              Read the 200-PDF engineering post
            </Link>{" "}
            <a
              href={REPO_URL}
              target="_blank"
              rel="noreferrer"
              className="btn btn--line"
            >
              Source on GitHub
            </a>
          </div>
          <InstallLine />
          <p className="scroll-hint" aria-hidden="true">
            Scroll to pull the page apart
          </p>
        </div>
      </div>

      <div className="bench__stage-wrap">
        <div ref={stageRef} className="bench__stage">
          <div className="table">
            <div className="table__ruler table__ruler--x" aria-hidden="true" />
            <div className="table__ruler table__ruler--y" aria-hidden="true" />
            <RegMark className="reg reg--tl" />
            <RegMark className="reg reg--tr" />
            <RegMark className="reg reg--bl" />
            <RegMark className="reg reg--br" />
            <div className="rig-wrap">
              <div ref={sheetRef} className="rig">
                <div className="plate plate--bg">
                  <img
                    src="/bench/bg.webp"
                    alt="Background layer of the scan, with the color portrait kept smooth and the text removed"
                    width={900}
                    height={1164}
                    decoding="async"
                  />
                  <span className="plate__tag plate__tag--bottom">
                    Background plate. Smooth tone, portrait kept.
                  </span>
                </div>
                <div className="plate plate--mask">
                  <img
                    src="/bench/mask.webp"
                    alt="One-bit text mask of the scan, 24 KB in CCITT Group 4, with the portrait excluded"
                    width={900}
                    height={1164}
                    decoding="async"
                  />
                  <span className="plate__tag">
                    Mask plate. 24 KB, 1-bit CCITT G4.
                  </span>
                </div>
                <div className="plate plate--orig">
                  <img
                    src="/bench/orig.webp"
                    alt="Original 4.75 MB scanned registry form with typed text, a color portrait, a red stamp and a blue signature"
                    width={900}
                    height={1164}
                    fetchPriority="high"
                  />
                </div>
                <div className="plate plate--proof">
                  <img
                    src="/bench/final.webp"
                    alt="The 66.4 KB output written by resma, matching the original form"
                    width={900}
                    height={1164}
                    decoding="async"
                  />
                  <span className="plate__tag plate__tag--proof">
                    Press proof. 66.4 KB.
                  </span>
                </div>
                <div ref={loupeRef} className="loupe" aria-hidden="true">
                  <div className="loupe__half loupe__half--in">
                    {hiRes && <img src="/bench/orig-hi.webp" alt="" />}
                  </div>
                  <div className="loupe__half loupe__half--out">
                    {hiRes && <img src="/bench/final-hi.webp" alt="" />}
                  </div>
                  <span className="loupe__label loupe__label--in">4.75 MB</span>{" "}
                  <span className="loupe__label loupe__label--out">
                    66.4 KB
                  </span>
                </div>
              </div>
            </div>
            <div className="table__meta">
              <span className="table__file">scan-with-photo.pdf</span>{" "}
              <span className="table__phase">{PHASES[phase]}</span>{" "}
              <span className="table__weight" aria-live="polite">
                {weight}
              </span>
            </div>
          </div>
        </div>
      </div>

      <div ref={laneRef} className="bench__lane">
        <div className="beat">
          <div className="beat__body">
            <p className="label">01 Separation</p>
            <h2 className="h2">Pull the page apart.</h2>
            <p className="copy">
              resma separates the text from the portrait. The text goes to a 24
              KB one-bit mask encoded with CCITT Group 4. The portrait is left
              out of the mask, so it stays smooth on the background plate
              instead of breaking into dots.
            </p>
            <ul className="legend">
              <li>
                <span className="legend__key legend__key--mask" />{" "}
                <span>Mask plate</span>{" "}
                <span className="legend__val">24 KB</span>
              </li>
              <li>
                <span className="legend__key legend__key--bg" />{" "}
                <span>Background plate</span>{" "}
                <span className="legend__val">continuous tone</span>
              </li>
              <li>
                <span className="legend__key legend__key--fg" />{" "}
                <span>Foreground layer</span>{" "}
                <span className="legend__val">ink colors</span>
              </li>
            </ul>
          </div>
        </div>

        <div className="beat">
          <div className="beat__body">
            <p className="label">02 Press proof</p>
            <h2 className="h2">
              4.75 MB in. <span className="reg-ink">66.4 KB</span> out.
            </h2>
            <p className="copy">
              The plates press back into one page that is 71.6 times smaller.
              The worst page still scores SSIM 0.9906 and SSIMULACRA2 77.93.
            </p>
            <dl className="stat-row">
              <div>
                <dt>Saved</dt>
                <dd>98.60%</dd>
              </div>
              <div>
                <dt>Smaller</dt>
                <dd>71.6x</dd>
              </div>
              <div>
                <dt>Worst SSIM</dt>
                <dd>0.9906</dd>
              </div>
            </dl>
          </div>
        </div>

        <div className="beat beat--last">
          <div className="beat__body">
            <p className="label">03 Loupe</p>
            <h2 className="h2">Check it under the loupe.</h2>
            <p className="copy">
              The left half of the loupe shows the 4.75 MB input and the right
              half shows the 66.4 KB output. Apple Vision OCR reads the output
              with a character error delta of 0.0007, one character in 1,520.
            </p>
            <div className="loupe-control">
              <label htmlFor="loupe-range" className="loupe-control__label">
                Move the loupe
              </label>{" "}
              <output htmlFor="loupe-range" className="loupe-control__region">
                {region}
              </output>
              <input
                id="loupe-range"
                type="range"
                min={0}
                max={LOUPE_PATH.length - 1}
                step={1}
                value={loupeT}
                aria-label="Compare 4.75 MB input and 66.4 KB output"
                aria-valuetext={`${region}, region ${loupeT + 1} of ${LOUPE_PATH.length}, input on the left, output on the right`}
                onChange={(e) => onLoupeRange(Number(e.target.value))}
                className="loupe-control__range"
              />
              <p className="loupe-control__hint">
                Use the arrow keys or drag. With a mouse you can also hover the
                page. On a phone, drag the loupe itself.
              </p>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}
