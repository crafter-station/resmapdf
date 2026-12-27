"use client";

import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useEffect, useId, useRef, useState } from "react";

interface ScanCompareProps {
  before: string;
  after: string;
  width: number;
  height: number;
  beforeAlt: string;
  afterAlt: string;
  file: string;
  page: string;
  sizeIn: string;
  sizeOut: string;
  saved: string;
  note: string;
  cohort?: string;
}

export function ScanCompare(props: ScanCompareProps) {
  const figRef = useRef<HTMLElement>(null);
  const [wipe, setWipe] = useState(50);
  const touched = useRef(false);
  const id = useId();

  useEffect(() => {
    gsap.registerPlugin(ScrollTrigger);
    const fig = figRef.current;
    if (!fig) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let last = -1;
    const st = ScrollTrigger.create({
      trigger: fig,
      start: "top 85%",
      end: "bottom 35%",
      onUpdate: (self) => {
        if (touched.current) return;
        const v = Math.round(88 - self.progress * 76);
        if (v !== last) {
          last = v;
          setWipe(v);
        }
      },
    });
    return () => st.kill();
  }, []);

  return (
    <figure ref={figRef} className="scan">
      <div
        className="scan__frame"
        style={{ "--t-wipe": `${wipe}%` } as React.CSSProperties}
      >
        <img
          src={props.before}
          alt={props.beforeAlt}
          width={props.width}
          height={props.height}
          loading="lazy"
          decoding="async"
          className="scan__img"
        />
        <img
          src={props.after}
          alt={props.afterAlt}
          width={props.width}
          height={props.height}
          loading="lazy"
          decoding="async"
          className="scan__img scan__img--after"
        />
        <span className="scan__seam" aria-hidden="true" />
        <span className="scan__tag scan__tag--in">
          Input {props.sizeIn}
        </span>{" "}
        <span className="scan__tag scan__tag--out">resma {props.sizeOut}</span>
      </div>
      <label htmlFor={id} className="sr-only">
        Wipe between input and resma output for {props.file}
      </label>
      <input
        id={id}
        type="range"
        min={0}
        max={100}
        value={wipe}
        onChange={(e) => {
          touched.current = true;
          setWipe(Number(e.target.value));
        }}
        className="scan__range"
      />
      <figcaption className="scan__cap">
        <span className="scan__file">{props.file}</span>{" "}
        <span className="scan__page">{props.page}</span>{" "}
        <span className="scan__nums">
          <span>
            {props.sizeIn} to {props.sizeOut}
          </span>{" "}
          <strong>{props.saved}</strong>
        </span>{" "}
        <span className="scan__note">{props.note}</span>
        {props.cohort ? (
          <>
            {" "}
            <span className="scan__cohort">
              <span className="scan__cohort-tag">Cohort total</span>{" "}
              {props.cohort}
            </span>
          </>
        ) : null}
      </figcaption>
    </figure>
  );
}
