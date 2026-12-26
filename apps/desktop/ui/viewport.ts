import type { DragTarget, Section, Surface, Variant } from "./model.ts";

export interface Point {
  x: number;
  y: number;
}

export interface Size {
  width: number;
  height: number;
}

/** Maps millimeters to pixels. The origin is the leading edge of the wing root. */
export interface Viewport {
  pxPerMm: number;
  origin: Point;
}

const MARGIN = { left: 72, right: 76, top: 64, bottom: 34 };
const HANDLE_REACH_PX = 16;
const LINE_REACH_PX = 6;

export function fit(variant: Variant, size: Size): Viewport {
  let halfSpan = 0;
  let front = 0;
  let back = 0;
  for (const surface of ["wing", "horizontalTail"] as const) {
    const offset = surfaceOffsetMm(variant, surface);
    for (const s of variant[surface].sections) {
      halfSpan = Math.max(halfSpan, s.positionMm);
      front = Math.min(front, offset + s.sweepOffsetMm);
      back = Math.max(back, offset + s.sweepOffsetMm + s.chordMm);
    }
  }
  const width = Math.max(50, size.width - MARGIN.left - MARGIN.right);
  const height = Math.max(50, size.height - MARGIN.top - MARGIN.bottom);
  const pxPerMm = Math.min(width / halfSpan, height / (back - front));
  return { pxPerMm, origin: { x: MARGIN.left, y: MARGIN.top - front * pxPerMm } };
}

export function surfaceOffsetMm(variant: Variant, surface: Surface): number {
  return surface === "wing" ? 0 : variant.horizontalTail.distanceFromWingMm;
}

export function toPx(view: Viewport, spanwiseMm: number, chordwiseMm: number): Point {
  return { x: view.origin.x + spanwiseMm * view.pxPerMm, y: view.origin.y + chordwiseMm * view.pxPerMm };
}

/** Finds what lies under a point: the nearest handle first, then a section line, then a panel. */
export function hitTest(variant: Variant, view: Viewport, point: Point): DragTarget | undefined {
  let best: DragTarget | undefined;
  let bestDistance = HANDLE_REACH_PX;
  const surfaces = ["wing", "horizontalTail"] as const;
  for (const surface of surfaces) {
    const offset = surfaceOffsetMm(variant, surface);
    variant[surface].sections.forEach((s, index) => {
      for (const part of ["leadingEdge", "trailingEdge"] as const) {
        if (!hasHandle(surface, index, part)) continue;
        const depth = part === "leadingEdge" ? 0 : s.chordMm;
        const handle = toPx(view, s.positionMm, offset + s.sweepOffsetMm + depth);
        const distance = Math.hypot(point.x - handle.x, point.y - handle.y);
        if (distance < bestDistance) {
          bestDistance = distance;
          best = { part, surface, index };
        }
      }
    });
  }
  if (best) return best;

  const spanwiseMm = (point.x - view.origin.x) / view.pxPerMm;
  const chordwiseMm = (point.y - view.origin.y) / view.pxPerMm;
  for (const surface of surfaces) {
    const { sections } = variant[surface];
    const depthMm = chordwiseMm - surfaceOffsetMm(variant, surface);
    const line = sections.findIndex(
      (s, i) =>
        i > 0 &&
        Math.abs(s.positionMm - spanwiseMm) * view.pxPerMm < LINE_REACH_PX &&
        depthMm >= s.sweepOffsetMm &&
        depthMm <= s.sweepOffsetMm + s.chordMm,
    );
    if (line > 0) return { part: "leadingEdge", surface, index: line };
    const outer = outerSectionOfPanelAt(sections, spanwiseMm, depthMm);
    if (outer > 0) return { part: "panel", surface, index: outer };
  }
  return undefined;
}

/** The leading edge of the wing root is the origin, so it cannot move. */
export function hasHandle(surface: Surface, index: number, part: "leadingEdge" | "trailingEdge"): boolean {
  return !(surface === "wing" && index === 0 && part === "leadingEdge");
}

function outerSectionOfPanelAt(sections: Section[], spanwiseMm: number, depthMm: number): number {
  return sections.findIndex((outer, i) => {
    const inner = sections[i - 1];
    if (!inner || spanwiseMm < inner.positionMm || spanwiseMm > outer.positionMm) return false;
    const at = (spanwiseMm - inner.positionMm) / (outer.positionMm - inner.positionMm);
    const front = inner.sweepOffsetMm + (outer.sweepOffsetMm - inner.sweepOffsetMm) * at;
    const chord = inner.chordMm + (outer.chordMm - inner.chordMm) * at;
    return depthMm >= front && depthMm <= front + chord;
  });
}
