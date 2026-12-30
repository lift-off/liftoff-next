import type { DesignResult } from "./backend.ts";
import { dragged, isStrengthView, sectionFieldRange, sectionsOf, surfacesOf, tailKind, valueAt } from "./model.ts";
import type { DragTarget, Section, Selection, StabilityLevel, Surface, Variant, View } from "./model.ts";
import { FROM_ABOVE, drawModel, solidOf } from "./solid.ts";
import { assumedParts } from "./texts.ts";
import type { Texts } from "./texts.ts";
import { fit, hasHandle, hitTest, insertButtonAt, insertButtons, surfaceOffsetMm, toPx } from "./viewport.ts";
import type { InsertButton, Point, Viewport } from "./viewport.ts";
import { NO_ZOOM, onZoom, panned, zoomedAt } from "./zoom.ts";
import type { Zoom } from "./zoom.ts";

export interface DrawingState {
  view: View;
  /** Where the spar and the joiner are shown. */
  stationMm: number;
  variant: Variant;
  selection: Selection;
  result: DesignResult | undefined;
  level: StabilityLevel;
  t: Texts;
  format(value: number, decimals?: number): string;
}

export interface DrawingEvents {
  select(selection: Selection): void;
  /** Called for each step of a drag or key press. Steps with the same `session` belong to one undo step. */
  change(variant: Variant, session: string): void;
  insertBreak(surface: Surface, positionMm: number): void;
}

interface Drag {
  target: DragTarget;
  start: Variant;
  from: Point;
  view: Viewport;
  session: string;
  pointerId: number;
}

const GRID_STEPS_MM = [5, 10, 20, 50, 100, 200, 500];
const MIN_GRID_PX = 9;
const MIN_LABEL_GAP_PX = 52;
/** For the drawing only. The calculation does not depend on it. */
const SPAR_CHORD_SHARE = 1 / 3;
const JOINER_HALF_LENGTH_MM = 130;

/** Draws the plan and turns pointer and keyboard input into changes of the variant. */
export class Drawing {
  readonly #svg: SVGSVGElement;
  readonly #events: DrawingEvents;
  #state: DrawingState | undefined;
  #view: Viewport = { pxPerMm: 1, origin: { x: 0, y: 0 } };
  #drag: Drag | undefined;
  #zoom = NO_ZOOM;
  /** The last pointer position while the user moves the zoomed drawing. */
  #panFrom: Point | undefined;
  #sessions = 0;

  constructor(svg: SVGSVGElement, events: DrawingEvents) {
    this.#svg = svg;
    this.#events = events;
    svg.addEventListener("pointerdown", (e) => this.#pointerDown(e));
    svg.addEventListener("pointermove", (e) => this.#pointerMove(e));
    svg.addEventListener("pointerup", () => this.#endDrag());
    svg.addEventListener("pointercancel", () => this.cancelDrag());
    svg.addEventListener("dblclick", (e) => this.#doubleClick(e));
    svg.addEventListener("keydown", (e) => this.#keyDown(e));
    window.addEventListener("keydown", (e) => {
      if (e.key === "Escape") this.cancelDrag();
    });
    onZoom(svg, (factor, at) => this.zoom(factor, at));
    new ResizeObserver(() => this.#render()).observe(svg);
  }

  get isDragging(): boolean {
    return this.#drag !== undefined;
  }

  /** Without a point, the middle stays where it is. */
  zoom(factor: number, at = { x: this.#svg.clientWidth / 2, y: this.#svg.clientHeight / 2 }): void {
    if (!this.#drag) this.#setZoom(zoomedAt(this.#zoom, factor, at, this.#size));
  }

  resetZoom(): void {
    if (!this.#drag) this.#setZoom(NO_ZOOM);
  }

  #setZoom(zoom: Zoom): void {
    this.#zoom = zoom;
    this.#render();
  }

  get #size() {
    return { width: this.#svg.clientWidth, height: this.#svg.clientHeight };
  }

  update(state: DrawingState): void {
    this.#state = state;
    this.#render();
  }

  #pointerDown(e: PointerEvent): void {
    if (e.button !== 0 || this.#drag || !this.#state) return;
    const from = this.#point(e);
    const button = this.#insertButtonAt(from);
    if (button) {
      this.#events.insertBreak(button.surface, button.positionMm);
      return;
    }
    const target = hitTest(this.#state.variant, this.#view, from);
    this.#svg.setPointerCapture(e.pointerId);
    if (!target) {
      this.#panFrom = from;
      return;
    }
    this.#drag = {
      target,
      from,
      start: this.#state.variant,
      view: this.#view,
      session: this.#nextSession(),
      pointerId: e.pointerId,
    };
    this.#events.select({ surface: target.surface, index: target.index });
    this.#showCursor(target);
  }

  #pointerMove(e: PointerEvent): void {
    if (!this.#state) return;
    const point = this.#point(e);
    if (this.#panFrom) {
      this.#setZoom(panned(this.#zoom, point.x - this.#panFrom.x, point.y - this.#panFrom.y, this.#size));
      this.#panFrom = point;
      return;
    }
    if (!this.#drag) {
      if (this.#insertButtonAt(point)) this.#svg.dataset["cursor"] = "button";
      else this.#showCursor(hitTest(this.#state.variant, this.#view, point));
      return;
    }
    const { target, start, from, view, session } = this.#drag;
    let dx = point.x - from.x;
    let dy = point.y - from.y;
    if (e.shiftKey) {
      if (Math.abs(dx) > Math.abs(dy)) dy = 0;
      else dx = 0;
    }
    this.#events.change(dragged(start, target, dx / view.pxPerMm, dy / view.pxPerMm), session);
  }

  #endDrag(): void {
    this.#panFrom = undefined;
    if (!this.#drag) return;
    this.#drag = undefined;
    this.#showCursor(undefined);
    this.#render();
  }

  /** Puts everything back to where the drag began. */
  cancelDrag(): void {
    this.#panFrom = undefined;
    if (!this.#drag) return;
    const { start, session, pointerId } = this.#drag;
    if (this.#svg.hasPointerCapture(pointerId)) this.#svg.releasePointerCapture(pointerId);
    this.#events.change(start, session);
    this.#endDrag();
  }

  #doubleClick(e: MouseEvent): void {
    if (!this.#state) return;
    const point = this.#point(e);
    const target = hitTest(this.#state.variant, this.#view, point);
    if (target?.part !== "panel") return;
    this.#events.insertBreak(target.surface, Math.round((point.x - this.#view.origin.x) / this.#view.pxPerMm));
  }

  #keyDown(e: KeyboardEvent): void {
    if (!this.#state || this.#drag || e.metaKey || e.ctrlKey || e.altKey) return;
    const step = e.shiftKey ? 10 : 1;
    const direction = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key];
    if (!direction) return;
    e.preventDefault();
    if (!e.repeat) this.#sessions++;
    const { variant, selection } = this.#state;
    // The wing root has no leading edge handle, so the keys change its chord.
    const part = hasHandle(selection.surface, selection.index, "leadingEdge") ? "leadingEdge" : "trailingEdge";
    const [dx, dy] = direction as [number, number];
    this.#events.change(dragged(variant, { part, ...selection }, dx, dy), `drawing-${this.#sessions}`);
  }

  #nextSession(): string {
    return `drawing-${++this.#sessions}`;
  }

  #point(e: MouseEvent): Point {
    const box = this.#svg.getBoundingClientRect();
    return { x: e.clientX - box.left, y: e.clientY - box.top };
  }

  #showCursor(target: DragTarget | undefined): void {
    this.#svg.dataset["cursor"] = !target ? (this.#zoom.scale > 1 ? "both" : "") : this.#drag ? "dragging" : this.#axis(target);
  }

  #axis(target: DragTarget): string {
    const sections = sectionsOf(this.#state!.variant, target.surface);
    const [min, max] = sectionFieldRange(sections, target.index, "positionMm");
    const tailMoves = target.surface === "horizontalTail" && target.part === "panel";
    return min === max || tailMoves ? "vertical" : "both";
  }

  #render(): void {
    const state = this.#state;
    const { width, height } = this.#size;
    if (!state || !width || !height) return;
    // A fixed scale during a drag keeps the point under the pointer.
    this.#view = this.#drag?.view ?? zoomed(fit(state.variant, { width, height }), this.#zoom);
    const { grid, stepMm } = drawGrid(this.#view);
    this.#svg.innerHTML =
      grid +
      drawModel(solidOf(state.variant), FROM_ABOVE, { ...this.#view.origin, pxPerMm: this.#view.pxPerMm }) +
      `<path class="center" d="M${this.#view.origin.x} 12V${height}"/>` +
      (this.#drag ? this.#surfaces(this.#drag.start, "ghost") : "") +
      this.#surfaces(state.variant, "surface") +
      (isStrengthView(state.view) ? this.#spar(state) : "") +
      this.#dimensions(state) +
      (isStrengthView(state.view) ? "" : this.#points(state)) +
      this.#handles(state) +
      (this.#drag || state.view !== "form" ? "" : this.#insertButtons(state.variant)) +
      `<text class="note" x="${width - 12}" y="${height - 52}" text-anchor="end">${state.t.grid(stepMm)}</text>` +
      `<text class="note" x="12" y="${height - 28}">${state.t.hint}</text>` +
      `<text class="note" x="12" y="${height - 12}">${assumedParts(state.t, state.variant)}</text>` +
      (tailKind(state.variant) === "v" ? `<text class="note" x="12" y="${height - 44}">${state.t.vTail.outline}</text>` : "");
  }

  /** Only the form view has these buttons. */
  #insertButtonAt(point: Point): InsertButton | undefined {
    const { view, variant } = this.#state!;
    return view === "form" ? insertButtonAt(variant, this.#view, point) : undefined;
  }

  #spar({ variant, view, stationMm }: DrawingState): string {
    const { sections } = variant.wing;
    const front = (mm: number) => valueAt(sections, mm, (s) => s.sweepOffsetMm) ?? 0;
    const chord = (mm: number) => valueAt(sections, mm, (s) => s.chordMm) ?? 0;
    const center = (mm: number) => front(mm) + chord(mm) * SPAR_CHORD_SHARE;
    const edge = (list: Section[], side: number) =>
      list.map(({ positionMm }) => {
        const width = valueAt(sections, positionMm, (s) => s.sparWidthMm) ?? 0;
        return this.#xy(positionMm, center(positionMm) + (side * width) / 2);
      });
    const spar = `<path class="spar" d="M${[...edge(sections, -1), ...edge([...sections].reverse(), 1)].join("L")}Z"/>`;
    const tipMm = sections.at(-1)!.positionMm;
    const at = Math.min(stationMm, tipMm);
    const cut = `<path class="station" d="M${this.#xy(at, front(at))}L${this.#xy(at, front(at) + chord(at))}"/>`;
    if (view === "spar") return spar + cut;
    const ends = [Math.max(0, at - JOINER_HALF_LENGTH_MM), Math.min(tipMm, at + JOINER_HALF_LENGTH_MM)];
    return `${spar}${cut}<path class="joiner" d="M${ends.map((mm) => this.#xy(mm, center(mm))).join("L")}"/>`;
  }

  #surfaces(variant: Variant, className: string): string {
    return surfacesOf(variant)
      .map((surface) => {
        const sections = sectionsOf(variant, surface);
        const at = (s: Section, chordShare: number) =>
          this.#xy(s.positionMm, surfaceOffsetMm(variant, surface) + s.sweepOffsetMm + s.chordMm * chordShare);
        const line = (list: Section[], share: number) => list.map((s) => at(s, share)).join("L");
        const outline = `<path class="${className}" d="M${line(sections, 0)}L${line([...sections].reverse(), 1)}Z"/>`;
        if (className === "ghost") return outline;
        const breaks = sections.slice(1, -1).map((s) => `M${at(s, 0)}L${at(s, 1)}`).join("");
        return `${outline}<path class="break" d="${breaks}"/><path class="quarter" d="M${line(sections, 0.25)}"/>`;
      })
      .join("");
  }

  #dimensions({ variant, selection, format }: DrawingState): string {
    const { sections } = variant.wing;
    const view = this.#view;
    let lines = "";
    let labels = "";
    const label = (x: number, y: number, anchor: string, text: string, more = "") =>
      `<text x="${round(x)}" y="${round(y)}" text-anchor="${anchor}"${more}>${text}</text>`;

    sections.forEach((s, i) => {
      const { x, y } = toPx(view, s.positionMm, s.sweepOffsetMm);
      lines += `M${round(x)} ${round(y - 8)}V22M${round(x - 4)} 32l8 -8`;
      const inner = sections[i - 1];
      if (!inner) return;
      const innerX = toPx(view, inner.positionMm, 0).x;
      lines += `M${round(innerX)} 28H${round(x)}`;
      if (x - innerX > 32) labels += label((x + innerX) / 2, 22, "middle", format(s.positionMm - inner.positionMm));
    });

    for (const surface of surfacesOf(variant)) {
      const all = sectionsOf(variant, surface);
      for (const i of labeledSections(all, view, selection.surface === surface ? selection.index : -1)) {
        const s = all[i]!;
        const isTip = i === all.length - 1;
        const side = isTip ? 14 : -10;
        const anchor = isTip ? "start" : "end";
        const top = toPx(view, s.positionMm, surfaceOffsetMm(variant, surface) + s.sweepOffsetMm);
        labels += label(top.x + side, top.y + (s.chordMm * view.pxPerMm) / 2 + 5, anchor, format(s.chordMm));
        if (i > 0 && s.sweepOffsetMm !== 0) {
          const sign = s.sweepOffsetMm > 0 ? "+" : "";
          labels += label(top.x + (isTip ? 14 : 12), top.y - 7, "start", sign + format(s.sweepOffsetMm), ' class="soft"');
        }
      }
    }

    if (variant.horizontalTail) {
      const { distanceFromWingMm } = variant.horizontalTail;
      const x = view.origin.x - 52;
      const wing = view.origin.y;
      const tail = toPx(view, 0, distanceFromWingMm).y;
      lines += `M${x} ${round(wing)}V${round(tail)}`;
      for (const y of [wing, tail]) lines += `M${x - 5} ${round(y)}H${round(view.origin.x - 14)}M${x - 4} ${round(y + 4)}l8 -8`;
      const middle = (wing + tail) / 2;
      labels += label(x - 6, middle, "middle", format(distanceFromWingMm), ` transform="rotate(-90 ${x - 6} ${round(middle)})"`);
    }
    return `<path class="dimension" d="${lines}"/>${labels}`;
  }

  #points({ variant, result, level, t, format }: DrawingState): string {
    const stability = result?.stability;
    if (!stability) return "";
    const { neutralPointMm } = stability;
    const centerOfGravityMm = stability.centersOfGravityMm[level];
    const cg = toPx(this.#view, 0, centerOfGravityMm);
    const np = toPx(this.#view, 0, neutralPointMm);
    const adoptedMm = variant.design.centerOfGravityMm;
    const adopted = toPx(this.#view, 0, adoptedMm ?? 0);
    const adoptedMark =
      adoptedMm === undefined
        ? ""
        : `<g transform="translate(${round(adopted.x)} ${round(adopted.y)})"><circle class="cg" r="4.5"/><text class="soft" x="-12" y="4" text-anchor="end">${t.adopted.short} ${format(adoptedMm, 0)}</text></g>`;
    const labelGap = (Math.max(0, 17 - Math.abs(np.y - cg.y)) / 2) * (np.y < cg.y ? -1 : 1);
    return (
      `<g transform="translate(${round(cg.x)} ${round(cg.y)})"><circle class="cg" r="8"/><path class="cg-fill" d="M0 0V-8A8 8 0 0 1 8 0ZM0 0V8A8 8 0 0 1 -8 0Z"/><text class="strong" x="16" y="${round(5 - labelGap)}">${t.centerOfGravityShort} ${format(centerOfGravityMm, 0)}</text></g>` +
      `<g transform="translate(${round(np.x)} ${round(np.y)})"><path class="np" d="M-7 0H7M0 -7V7"/><text x="16" y="${round(5 + labelGap)}">${t.neutralPointShort} ${format(neutralPointMm, 0)}</text></g>` +
      adoptedMark
    );
  }

  #handles({ variant, selection }: DrawingState): string {
    let circles = "";
    for (const surface of surfacesOf(variant)) {
      sectionsOf(variant, surface).forEach((s, index) => {
        const selected = selection.surface === surface && selection.index === index;
        for (const part of ["leadingEdge", "trailingEdge"] as const) {
          if (!hasHandle(surface, index, part)) continue;
          const depth = s.sweepOffsetMm + (part === "leadingEdge" ? 0 : s.chordMm);
          const { x, y } = toPx(this.#view, s.positionMm, surfaceOffsetMm(variant, surface) + depth);
          circles += `<circle class="handle${selected ? " selected" : ""}" cx="${round(x)}" cy="${round(y)}" r="${selected ? 7.5 : 5.5}"/>`;
        }
      });
    }
    return circles;
  }

  #insertButtons(variant: Variant): string {
    return insertButtons(variant, this.#view)
      .map(({ center: { x, y } }) => `<g class="insert" transform="translate(${round(x)} ${round(y)})"><circle r="10"/><path d="M-4.5 0H4.5M0 -4.5V4.5"/></g>`)
      .join("");
  }

  #xy(spanwiseMm: number, chordwiseMm: number): string {
    const { x, y } = toPx(this.#view, spanwiseMm, chordwiseMm);
    return `${round(x)} ${round(y)}`;
  }
}

function zoomed({ pxPerMm, origin }: Viewport, { scale, x, y }: Zoom): Viewport {
  return { pxPerMm: pxPerMm * scale, origin: { x: x + origin.x * scale, y: y + origin.y * scale } };
}

function drawGrid({ pxPerMm, origin }: Viewport): { grid: string; stepMm: number } {
  const stepMm = GRID_STEPS_MM.find((mm) => mm * pxPerMm >= MIN_GRID_PX) ?? 1000;
  const minor = stepMm * pxPerMm;
  const pattern = (id: string, size: number) =>
    `<pattern id="${id}" x="${origin.x}" y="${origin.y}" width="${size}" height="${size}" patternUnits="userSpaceOnUse"><path d="M${size} 0H0V${size}"/></pattern>`;
  return {
    stepMm,
    grid: `<defs>${pattern("minor", minor)}${pattern("major", minor * 5)}</defs><rect class="grid" fill="url(#minor)"/><rect class="grid" fill="url(#major)"/>`,
  };
}

/** Picks the sections whose labels do not collide. The selected one always gets a label. */
function labeledSections(sections: Section[], view: Viewport, selected: number): number[] {
  const order = [selected, 0, sections.length - 1, ...sections.keys()].filter((i) => i >= 0);
  const chosen: number[] = [];
  for (const i of order) {
    const position = sections[i]!.positionMm;
    const free = chosen.every((c) => Math.abs(sections[c]!.positionMm - position) * view.pxPerMm >= MIN_LABEL_GAP_PX);
    if (free) chosen.push(i);
  }
  return chosen;
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}
