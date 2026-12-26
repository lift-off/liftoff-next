import type { SparStation } from "./backend.ts";
import { sectionsOf, surfacesOf } from "./model.ts";
import type { Section, Surface, Variant } from "./model.ts";
import type { Texts } from "./texts.ts";
import { surfaceOffsetMm } from "./viewport.ts";

type Format = (value: number, decimals?: number, minDecimals?: number) => string;

/** A position behind the leading edge of the wing root. */
export interface RootMark {
  name: string;
  atMm: number;
  kind: "" | "strong" | "np";
}

/** The airfoil of the wing root with marks. Without an outline, only the chord. */
export function rootProfile(outline: [number, number][] | undefined, chordMm: number, marks: RootMark[], format: Format): string {
  const back = Math.max(chordMm, ...marks.map(({ atMm }) => atMm));
  const front = Math.min(0, ...marks.map(({ atMm }) => atMm));
  const scale = 340 / (back - front);
  const x = (mm: number) => round(8 + (mm - front) * scale);
  const points = (outline ?? []).map(([px, py]) => `${x(px * chordMm)} ${round(46 - py * chordMm * scale)}`);
  const labelX = Math.min(250, Math.max(...marks.map(({ atMm }) => x(atMm))) + 12);
  const lines = marks.map(({ name, atMm, kind }, i) => {
    const y = 92 + i * 17;
    return `<path class="leader ${kind}" d="M${x(atMm)} 12V${y}H${labelX}"/><text class="${kind === "strong" ? kind : ""}" x="${labelX + 5}" y="${y + 4}">${name} ${format(atMm, 0)} mm</text>`;
  });
  return `<svg class="profile" viewBox="0 0 360 ${86 + marks.length * 17}"><path class="surface" d="${points.length > 0 ? `M${points.join("L")}Z` : `M${x(0)} 46H${x(chordMm)}`}"/>${lines.join("")}</svg>`;
}

/** Spar caps, web and the joiner between them, to scale. */
export function crossSection(station: SparStation, joiner?: { width: number; height: number; isRound: boolean }): string {
  const { sparWidthMm: width, sparCapHeightMm: cap, shearWebHeightMm: web } = station;
  const height = web + 2 * cap;
  const size = Math.max(width, height, joiner?.width ?? 0, joiner?.height ?? 0) * 1.06;
  const box = (className: string, w: number, h: number, y = -h / 2, radius = 0) =>
    `<rect class="${className}" x="${-w / 2}" y="${y}" width="${w}" height="${h}" rx="${radius}"/>`;
  const rod = joiner ? box("rod", joiner.width, Math.max(0, joiner.height), undefined, joiner.isRound ? joiner.width / 2 : 0) : "";
  return `<svg viewBox="${-size / 2} ${-size / 2} ${size} ${size}">${box("web", width, web)}${box("cap", width, cap, -height / 2)}${box("cap", width, cap, web / 2)}${rod}</svg>`;
}

/** The cross-section of the spar with the letters of the spar table. Not to scale. */
export function sparSketch(): string {
  const dimension = (x: number, from: number, to: number, letter: string) =>
    `<path class="dimension" d="M${x} ${from}V${to}M${x - 3} ${from}h6M${x - 3} ${to}h6"/><text x="${x + 5}" y="${(from + to) / 2 + 3}">${letter}</text>`;
  return `<svg class="sketch" viewBox="0 0 190 118">
    <path class="skin" d="M4 14Q60 2 130 14M4 104Q60 112 130 104"/>
    <rect class="web" x="45" y="16" width="44" height="86"/>
    <rect class="cap" x="45" y="16" width="44" height="14"/><rect class="cap" x="45" y="88" width="44" height="14"/>
    <path class="wall" d="M44 16V102M90 16V102"/>
    <path class="dimension" d="M45 60H89M45 57v6M89 57v6"/><text x="64" y="55">b</text>
    ${dimension(104, 16, 30, "t")}${dimension(120, 30, 88, "h1")}${dimension(142, 16, 102, "h")}${dimension(164, 9, 108, "H")}
    <path class="dimension" d="M20 74H43M91 74H100"/><text x="10" y="78">t1</text>
  </svg>`;
}

/** Both halves seen from above, without labels. */
export function topView(variant: Variant): string {
  const { halfSpanMm, frontMm, backMm } = extent(variant);
  const outlines = surfacesOf(variant).map((surface) => {
    const { edges, breaks } = surfacePath(variant, surface, (x, y) => `${round(x)} ${round(y)}`);
    return `<path class="surface" d="${edges}"/><path class="break" d="${breaks}"/>`;
  });
  const half = outlines.join("");
  const margin = halfSpanMm * 0.02;
  return `<svg class="top-view" viewBox="${round(-halfSpanMm - margin)} ${round(frontMm - margin)} ${round(2 * (halfSpanMm + margin))} ${round(backMm - frontMm + 2 * margin)}">
    <g transform="scale(-1 1)">${half}</g>${half}<path class="center" d="M0 ${frontMm - margin}V${backMm + margin}"/></svg>`;
}

const SCALES = [1, 2, 2.5, 5, 10, 15, 20, 25, 50];
/** Room for the labels, in millimeters on paper. */
const PLAN_MARGIN = { left: 11, right: 9, top: 14, bottom: 14 };
const CHECK_LENGTH_MM = 100;

/** The largest usual scale at which the right half fits, as 1 to n. */
export function planScale(variant: Variant, widthMm: number, heightMm: number): number {
  const { halfSpanMm, frontMm, backMm } = extent(variant);
  const { left, right, top, bottom } = PLAN_MARGIN;
  const needed = Math.max(halfSpanMm / (widthMm - left - right), (backMm - frontMm) / (heightMm - top - bottom));
  return SCALES.find((scale) => scale >= needed) ?? Math.ceil(needed / 10) * 10;
}

/** The right half with its dimensions, to scale on paper. */
export function scalePlan(variant: Variant, scale: number, widthMm: number, t: Texts, format: Format): string {
  const { frontMm, backMm } = extent(variant);
  const { left, top, bottom } = PLAN_MARGIN;
  const height = round((backMm - frontMm) / scale + top + bottom);
  const x = (mm: number) => round(left + mm / scale);
  const y = (mm: number) => round(top + (mm - frontMm) / scale);
  const text = (atX: number, atY: number, anchor: string, value: string) =>
    `<text x="${round(atX)}" y="${round(atY)}" text-anchor="${anchor}">${value}</text>`;

  let drawing = "";
  for (const surface of surfacesOf(variant)) {
    const { edges, breaks, quarter } = surfacePath(variant, surface, (px, py) => `${x(px)} ${y(py)}`);
    drawing += `<path class="surface" d="${edges}"/><path class="break" d="${breaks}"/><path class="quarter" d="${quarter}"/>`;
    const offset = surfaceOffsetMm(variant, surface);
    const sections = sectionsOf(variant, surface);
    let lastLabel = -Infinity;
    sections.forEach((s, i) => {
      const isTip = i === sections.length - 1;
      const middle = y(offset + s.sweepOffsetMm + s.chordMm / 2) + 1;
      // The label of the tip is always free, because it stands outside.
      if (!isTip && x(s.positionMm) - lastLabel < 8) return;
      lastLabel = x(s.positionMm);
      drawing += text(x(s.positionMm) + (isTip ? 1 : -1), middle, isTip ? "start" : "end", format(s.chordMm));
    });
  }
  const { sections } = variant.wing;
  let lines = `M${x(0)} 7H${x(sections.at(-1)!.positionMm)}`;
  let lastX = -Infinity;
  sections.forEach((s) => {
    lines += `M${x(s.positionMm)} 5.5V${round(y(s.sweepOffsetMm) - 1)}`;
    if (x(s.positionMm) - lastX < 8) return;
    lastX = x(s.positionMm);
    drawing += text(lastX, 4.5, "middle", format(s.positionMm));
  });
  const rulerY = height - 5;
  const ticks = Array.from({ length: 11 }, (_, i) => `M${left + i * 10} ${rulerY}v${i % 5 === 0 ? -3 : -2}`).join("");
  return `<svg class="scale-plan" width="${widthMm}mm" height="${height}mm" viewBox="0 0 ${widthMm} ${height}">
    <path class="center" d="M${x(0)} 8V${height - bottom + 2}"/>${drawing}<path class="dimension" d="${lines}"/>
    <path class="ruler" d="M${left} ${rulerY}h${CHECK_LENGTH_MM}${ticks}"/>${text(left + CHECK_LENGTH_MM + 2, rulerY, "start", t.reports.checkLength)}</svg>`;
}

function extent(variant: Variant): { halfSpanMm: number; frontMm: number; backMm: number } {
  const edges = surfacesOf(variant).flatMap((surface) => {
    const offset = surfaceOffsetMm(variant, surface);
    return sectionsOf(variant, surface).map((s) => ({ s, front: offset + s.sweepOffsetMm }));
  });
  return {
    halfSpanMm: Math.max(...edges.map(({ s }) => s.positionMm)),
    frontMm: Math.min(...edges.map(({ front }) => front)),
    backMm: Math.max(...edges.map(({ s, front }) => front + s.chordMm)),
  };
}

function surfacePath(variant: Variant, surface: Surface, point: (x: number, y: number) => string) {
  const sections = sectionsOf(variant, surface);
  const offset = surfaceOffsetMm(variant, surface);
  const at = (s: Section, share: number) => point(s.positionMm, offset + s.sweepOffsetMm + s.chordMm * share);
  const line = (list: Section[], share: number) => list.map((s) => at(s, share)).join("L");
  return {
    edges: `M${line(sections, 0)}L${line([...sections].reverse(), 1)}Z`,
    breaks: sections.slice(1, -1).map((s) => `M${at(s, 0)}L${at(s, 1)}`).join(""),
    quarter: `M${line(sections, 0.25)}`,
  };
}

function round(value: number): number {
  return Math.round(value * 100) / 100;
}
