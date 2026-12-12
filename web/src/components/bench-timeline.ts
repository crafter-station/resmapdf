export interface BenchState {
  tilt: number;
  sep: number;
  film: number;
  bg: number;
  orig: number;
  labels: number;
  drop: number;
  proof: number;
  loupe: number;
  phase: 0 | 1 | 2 | 3;
}

export const BEAT_STOPS: readonly number[] = [0, 1 / 3, 2 / 3, 1];

const clamp01 = (v: number) => (v < 0 ? 0 : v > 1 ? 1 : v);

const ramp = (p: number, a: number, b: number) => clamp01((p - a) / (b - a));

const smooth = (t: number) => t * t * (3 - 2 * t);

const hold = (
  p: number,
  inA: number,
  inB: number,
  outA: number,
  outB: number,
) => smooth(ramp(p, inA, inB)) * (1 - smooth(ramp(p, outA, outB)));

const phaseOf = (p: number): BenchState["phase"] =>
  p < 0.16 ? 0 : p < 0.52 ? 1 : p < 0.8 ? 2 : 3;

export function benchState(progress: number): BenchState {
  const p = clamp01(progress);
  const sep = hold(p, 0.12, 0.3, 0.42, 0.54);
  return {
    tilt: hold(p, 0.06, 0.26, 0.6, 0.74),
    sep,
    film: sep,
    bg: 1,
    orig: 1 - smooth(ramp(p, 0.1, 0.18)),
    labels: hold(p, 0.2, 0.28, 0.44, 0.5),
    proof: smooth(ramp(p, 0.5, 0.56)),
    drop: 1 - smooth(ramp(p, 0.5, 0.62)),
    loupe: smooth(ramp(p, 0.76, 0.86)),
    phase: phaseOf(p),
  };
}

export function flatState(progress: number): BenchState {
  const phase = phaseOf(clamp01(progress));
  return {
    tilt: 0,
    sep: 0,
    film: phase === 1 ? 1 : 0,
    bg: phase === 1 ? 0 : 1,
    orig: phase === 0 ? 1 : 0,
    labels: phase === 1 ? 1 : 0,
    proof: phase >= 2 ? 1 : 0,
    drop: 0,
    loupe: phase === 3 ? 1 : 0,
    phase,
  };
}

export function mobileProgress(
  scroll: number,
  start: number,
  stuck: number,
  end: number,
): number {
  if (scroll <= 0) {
    return 0;
  }
  if (scroll <= stuck) {
    return stuck > start
      ? 0.3 * clamp01((scroll - start) / (stuck - start))
      : 0.3;
  }
  return end > stuck
    ? 0.3 + 0.7 * clamp01((scroll - stuck) / (end - stuck))
    : 1;
}

export interface LoupeStop {
  x: number;
  y: number;
  name: string;
}

export const LOUPE_PATH: readonly LoupeStop[] = [
  { x: 0.3, y: 0.5, name: "Typed paragraph text" },
  { x: 0.24, y: 0.1, name: "Form title" },
  { x: 0.78, y: 0.24, name: "Color portrait" },
  { x: 0.81, y: 0.86, name: "Red notary stamp" },
  { x: 0.2, y: 0.88, name: "Blue ink signature" },
];

export function loupeAt(t: number): LoupeStop {
  const v = clamp01(t) * (LOUPE_PATH.length - 1);
  const i = Math.min(LOUPE_PATH.length - 2, Math.floor(v));
  const f = v - i;
  const a = LOUPE_PATH[i];
  const b = LOUPE_PATH[i + 1];
  const nearest = LOUPE_PATH[Math.round(v)];
  return {
    x: a.x + (b.x - a.x) * f,
    y: a.y + (b.y - a.y) * f,
    name: nearest.name,
  };
}

export function laneFade(top: number, laneTop: number) {
  return clamp01((top - laneTop - 2) / 24);
}

export function headerFade(top: number, headerBottom: number) {
  return clamp01((top - headerBottom + 24) / 32);
}
