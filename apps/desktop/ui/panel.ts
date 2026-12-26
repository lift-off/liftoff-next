import type { DesignResult, JoinerMaterial, Performance, Problem, SparStation, Stability } from "./backend.ts";
import { lineChart, nearestPoint } from "./charts.ts";
import { element, infoButton } from "./dom.ts";
import { joinerShape, sparConstruction } from "./model.ts";
import type { StabilityLevel, Variant, View } from "./model.ts";
import { problemText } from "./texts.ts";
import type { Term, Texts } from "./texts.ts";

export interface PanelState {
  view: View;
  variant: Variant;
  result: DesignResult | undefined;
  level: StabilityLevel;
  /** Where the spar and the joiner are shown. */
  stationMm: number;
  /** Of the wing root, with the chord 1. */
  rootOutline: [number, number][] | undefined;
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

export interface PanelEvents {
  selectStation(positionMm: number): void;
}

const LEVELS: StabilityLevel[] = ["safe", "glide", "speed"];
const MAX_LABELED_STATIONS = 24;
const MATERIALS: JoinerMaterial[] = ["carbon", "glass", "steel"];

/** The results of a view, below the drawing. */
export class Panel {
  readonly #root: HTMLElement;
  readonly #events: PanelEvents;
  #state: PanelState | undefined;
  /** Row of the performance table under the pointer. */
  #hovered: number | undefined;
  /** Must survive an update, or a drag of the slider would end. */
  #slider: HTMLInputElement | undefined;

  constructor(root: HTMLElement, events: PanelEvents) {
    this.#root = root;
    this.#events = events;
  }

  update(state: PanelState): void {
    if (state.view !== this.#state?.view || state.t !== this.#state.t) this.#slider = undefined;
    this.#state = state;
    this.#root.hidden = state.view === "form";
    this.#root.dataset["view"] = state.view;
    const { view, result } = state;
    if (view === "form" || !result) return;
    const { stability, performance, spar, problem, sparProblem } = result;
    if (view === "centerOfGravity") this.#show(stability && this.#centerOfGravity(stability), problem);
    if (view === "performance") this.#show(performance && this.#performance(performance), problem);
    if (view === "spar") this.#show(spar && this.#spar(spar.stations, spar.maxLiftN), sparProblem);
    if (view === "wingJoiner") {
      if (spar && this.#slider && this.#root.contains(this.#slider)) {
        this.#root.lastElementChild!.replaceWith(this.#rods(spar.stations));
        this.#updateSlider(spar.stations);
      } else {
        this.#show(spar && this.#joiner(spar.stations), sparProblem);
      }
    }
  }

  #show(content: HTMLElement[] | undefined, problem: Problem | undefined): void {
    const { t, format } = this.#state!;
    if (content) this.#root.replaceChildren(...content);
    else if (problem) this.#root.replaceChildren(element("p", { className: "problem", textContent: problemText(t, problem, format) }));
  }

  #centerOfGravity(stability: Stability): HTMLElement[] {
    const { t, format, variant } = this.#state!;
    const mm = (value: number) => format(value, 0);
    const rows = stability.range.map((row) => ({
      cells: [
        format(row.liftCoefficient, 2, 1),
        mm(row.centerOfPressureMm),
        ...LEVELS.map((level) => mm(row.centersOfGravityMm[level])),
        row.decalageDegrees === undefined ? "–" : `${format(row.decalageDegrees, 1, 1)}°`,
      ],
      isSelected: Math.abs(row.liftCoefficient - (variant.design.liftCoefficient ?? 0)) < 0.01,
    }));
    const heads = [
      t.liftCoefficientShort,
      this.#term("centerOfPressure"),
      ...LEVELS.map((level) => t.levels[level]),
      this.#term("decalage"),
    ];
    const facts = this.#facts([
      [[this.#term("neutralPointMethods"), " Althaus"], `${mm(stability.althausMm)} mm`],
      [["Perseke"], `${mm(stability.persekeMm)} mm`],
      [["Schenk"], `${mm(stability.schenkMm)} mm`],
      [[this.#term("meanAerodynamicChord")], `${mm(stability.meanAerodynamicChordMm)} mm`],
      [[this.#term("tailArm")], `${mm(stability.tailArmMm)} mm`],
    ]);
    const profile = element("div");
    profile.innerHTML = this.#rootProfile(stability);
    return [element("div", {}, profile, facts), table(heads, rows)];
  }

  /** The airfoil of the wing root with the centers of gravity and the neutral point. */
  #rootProfile(stability: Stability): string {
    const { rootOutline, level, variant, t, format } = this.#state!;
    const chord = variant.wing.sections[0]!.chordMm;
    const marks = [
      ...LEVELS.map((name) => ({ name: t.levels[name], at: stability.centersOfGravityMm[name], isStrong: name === level })),
      { name: t.neutralPointShort, at: stability.neutralPointMm, isStrong: false },
    ];
    const back = Math.max(chord, ...marks.map(({ at }) => at));
    const front = Math.min(0, ...marks.map(({ at }) => at));
    const scale = 340 / (back - front);
    const x = (mm: number) => Math.round((8 + (mm - front) * scale) * 10) / 10;
    const outline = (rootOutline ?? []).map(([px, py]) => `${x(px * chord)} ${Math.round((46 - py * chord * scale) * 10) / 10}`);
    const labelX = Math.min(250, Math.max(...marks.map(({ at }) => x(at))) + 12);
    const lines = marks.map(({ name, at, isStrong }, i) => {
      const y = 92 + i * 17;
      const mark = i === LEVELS.length ? "np" : isStrong ? "strong" : "";
      return `<path class="leader ${mark}" d="M${x(at)} 12V${y}H${labelX}"/><text class="${isStrong ? "strong" : ""}" x="${labelX + 5}" y="${y + 4}">${name} ${format(at, 0)} mm</text>`;
    });
    return `<svg class="profile" viewBox="0 0 360 150"><path class="surface" d="${outline.length > 0 ? `M${outline.join("L")}Z` : `M${x(0)} 46H${x(chord)}`}"/>${lines.join("")}</svg>`;
  }

  #performance(performance: Performance): HTMLElement[] {
    const { t, format, variant } = this.#state!;
    const { points } = performance;
    if (points.length === 0) return [element("p", { className: "problem", textContent: t.noPolars })];
    const design = nearest(points.map((p) => p.liftCoefficient), variant.design.liftCoefficient ?? 0);
    const selected = this.#hovered !== undefined && this.#hovered < points.length ? this.#hovered : design;
    const hover = (index: number | undefined) => {
      if (index === this.#hovered) return;
      this.#hovered = index;
      this.update(this.#state!);
    };

    const speeds = points.map((p) => p.speedMPerS);
    const xRange = [Math.min(...speeds), Math.max(...speeds)] as const;
    const chart = (term: Term, decimals: number, value: (p: Performance["points"][number]) => number) => {
      const label = t.chart(format(value(points[selected]!), decimals, decimals), format(speeds[selected]!, 1, 1));
      const plot = element("div", { ariaLabel: `${t.terms[term][0]}: ${label}`, role: "img" });
      plot.innerHTML = lineChart({
        points: points.map((p) => ({ x: p.speedMPerS, y: value(p), isUncertain: p.isUncertain })),
        xRange,
        selected,
        label,
        format,
      });
      plot.addEventListener("pointermove", (e) => {
        const box = plot.getBoundingClientRect();
        hover(nearestPoint(speeds, xRange, (e.clientX - box.left) / box.width));
      });
      return element("div", {}, element("h3", {}, this.#term(term)), plot);
    };
    const charts = element("div", {}, chart("glideRatio", 1, (p) => p.glideRatio), chart("sinkRate", 2, (p) => p.sinkRateMPerS));
    charts.addEventListener("pointerleave", () => hover(undefined));

    const heads = [
      t.liftCoefficientShort,
      ...(["speed", "reynolds", "dragCoefficient", "glideRatio", "sinkRate", "decalage"] as const).map((term) => this.#term(term)),
    ];
    const rows = points.map((p, i) => ({
      cells: [
        format(p.liftCoefficient, 1, 1),
        format(p.speedMPerS, 1, 1),
        format(p.reynolds / 1000, 0),
        format(p.dragCoefficient, 4, 4),
        format(p.glideRatio, 1, 1),
        format(p.sinkRateMPerS, 2, 2),
        `${format(p.decalageDegrees, 1, 1)}°`,
      ],
      isSelected: i === selected,
      isUncertain: p.isUncertain,
    }));
    const index = this.#facts([
      [[this.#term("performanceIndex"), " Allround"], format(performance.allroundIndex, 2, 2)],
      [[t.thermal], format(performance.thermalIndex, 2, 2)],
      [["Speed"], format(performance.speedIndex, 2, 2)],
    ]);
    const note = element("p", { className: "note", textContent: t.uncertainPoints, hidden: !points.some((p) => p.isUncertain) });
    return [charts, element("div", {}, table(heads, rows), index, note)];
  }

  #spar(stations: SparStation[], maxLiftN: number): HTMLElement[] {
    const { t, format, variant, stationMm } = this.#state!;
    const isCarbon = sparConstruction(variant) === "carbon";
    const value = (s: SparStation) => (isCarbon ? s.rovingCount : s.sparCapHeightMm);
    const highest = Math.max(...stations.map(value)) || 1;
    const selected = nearest(stations.map((s) => s.positionMm), stationMm);
    const labelEvery = Math.ceil(stations.length / 12);
    const bars = stations.map((s, i) => {
      const bar = element("i");
      bar.style.height = `${(value(s) / highest) * 100}%`;
      const isLabeled = i % labelEvery === 0;
      const amount = format(value(s), isCarbon ? 0 : 1);
      const hasAmount = isLabeled || stations.length <= MAX_LABELED_STATIONS;
      const button = element(
        "button",
        { type: "button", ariaPressed: String(i === selected), ariaLabel: `${format(s.positionMm, 0)} mm: ${amount}` },
        element("b", { textContent: hasAmount ? amount : "" }),
        element("span", {}, bar),
        element("small", { textContent: isLabeled ? format(s.positionMm, 0) : "" }),
      );
      button.addEventListener("click", () => this.#events.selectStation(s.positionMm));
      return button;
    });
    const title = element("h3", {}, isCarbon ? t.rovingsPerCap : t.capHeights, this.#info("rovings"));

    const station = stations[selected]!;
    const cut = element("div", { className: "cut" });
    cut.innerHTML = crossSection(station);
    const facts = this.#facts([
      [[t.terms.sparWidthMm[0]!], `${format(station.sparWidthMm, 1)} mm`],
      [[this.#term("sparCap")], `${format(station.sparCapHeightMm, 2)} mm`],
      [[this.#term("shearWeb")], `${format(station.shearWebHeightMm, 1)} mm`],
      [[this.#term("shearWebThickness")], `${format(station.shearWebThicknessMm, 2)} mm`],
      [[this.#term("bendingMoment")], `${format(station.bendingMomentNm, 1)} Nm`],
      [[this.#term("shearForce")], `${format(station.shearForceN, 0)} N`],
      [[this.#term("coreShearCapacity")], `${format(station.coreShearCapacityN, 0)} N`],
    ]);
    return [
      element("div", {}, title, element("div", { className: "bars" }, ...bars), element("p", { className: "note", textContent: t.sparNote(format(maxLiftN, 0)) })),
      element("div", {}, element("h3", { textContent: t.cut(format(station.positionMm, 0)) }), element("div", { className: "cut-row" }, cut, facts)),
    ];
  }

  #joiner(stations: SparStation[]): HTMLElement[] {
    const { t } = this.#state!;
    const slider = element("input", { type: "range", min: "0", step: "1", ariaLabel: t.joinerPosition });
    slider.addEventListener("input", () => {
      const station = this.#state!.result?.spar?.stations[Number(slider.value)];
      if (station) this.#events.selectStation(station.positionMm);
    });
    this.#slider = slider;
    const title = element("h3", {}, t.joinerPosition, this.#info("joiner"), element("b"));
    const content = [element("label", {}, title, slider), this.#rods(stations)];
    this.#updateSlider(stations);
    return content;
  }

  #updateSlider(stations: SparStation[]): void {
    const { stationMm, format } = this.#state!;
    const slider = this.#slider!;
    const selected = nearest(stations.map((s) => s.positionMm), stationMm);
    slider.max = String(stations.length - 1);
    slider.value = String(selected);
    slider.parentElement!.querySelector("b")!.textContent = `${format(stations[selected]!.positionMm, 0)} mm`;
  }

  #rods(stations: SparStation[]): HTMLElement {
    const { t, format, variant, stationMm } = this.#state!;
    const station = stations[nearest(stations.map((s) => s.positionMm), stationMm)]!;
    const { maxWidthMm, maxHeightMm } = station.wingJoiner;
    const isRound = joinerShape(variant) === "round";
    const room = Math.max(0, isRound ? Math.min(maxWidthMm, maxHeightMm) : maxWidthMm);
    const cards = MATERIALS.map((material) => {
      const { sizeMm, fits } = station.wingJoiner[material];
      const size = format(sizeMm ?? 0, 1, 1);
      const text = sizeMm === undefined ? "–" : isRound ? `ø ${size} mm` : `${size} × ${format(maxHeightMm, 1, 1)} mm`;
      const cut = element("div", { className: "cut" });
      cut.innerHTML = crossSection(station, sizeMm === undefined ? undefined : { width: sizeMm, height: isRound ? sizeMm : maxHeightMm, isRound });
      const verdict = element("small", { textContent: fits ? t.joinerFits(format(room, 1)) : t.joinerTooBig(format(room, 1)) });
      verdict.classList.toggle("problem", !fits);
      return element("div", {}, cut, element("div", {}, t.joinerMaterials[material], element("b", { textContent: text }), verdict));
    });
    return element("div", { className: "rods" }, ...cards);
  }

  #term(term: Term): HTMLElement {
    return element("span", {}, this.#state!.t.terms[term][0]!, this.#info(term));
  }

  #info(term: Term): HTMLElement {
    const { t } = this.#state!;
    const [name, explanation] = t.terms[term] as [string, string];
    return infoButton(name, explanation, t.explain(name));
  }

  #facts(facts: [(Node | string)[], string][]): HTMLElement {
    return element("dl", {}, ...facts.flatMap(([name, value]) => [element("dt", {}, ...name), element("dd", { textContent: value })]));
  }
}

function table(heads: (Node | string)[], rows: { cells: string[]; isSelected: boolean; isUncertain?: boolean }[]): HTMLElement {
  const body = rows.map(({ cells, isSelected, isUncertain }) => {
    const row = element("tr", {}, ...cells.map((textContent) => element("td", { textContent })));
    row.classList.toggle("selected", isSelected);
    row.classList.toggle("uncertain", isUncertain ?? false);
    return row;
  });
  const head = element("tr", {}, ...heads.map((content) => element("th", { scope: "col" }, content)));
  return element("table", {}, element("thead", {}, head), element("tbody", {}, ...body));
}

/** Spar caps, web and the joiner between them, to scale. */
function crossSection(station: SparStation, joiner?: { width: number; height: number; isRound: boolean }): string {
  const { sparWidthMm: width, sparCapHeightMm: cap, shearWebHeightMm: web } = station;
  const height = web + 2 * cap;
  const size = Math.max(width, height, joiner?.width ?? 0, joiner?.height ?? 0) * 1.06;
  const box = (className: string, w: number, h: number, y = -h / 2, radius = 0) =>
    `<rect class="${className}" x="${-w / 2}" y="${y}" width="${w}" height="${h}" rx="${radius}"/>`;
  const rod = joiner ? box("rod", joiner.width, Math.max(0, joiner.height), undefined, joiner.isRound ? joiner.width / 2 : 0) : "";
  return `<svg viewBox="${-size / 2} ${-size / 2} ${size} ${size}">${box("web", width, web)}${box("cap", width, cap, -height / 2)}${box("cap", width, cap, web / 2)}${rod}</svg>`;
}

function nearest(values: number[], wanted: number): number {
  return values.reduce((best, value, i) => (Math.abs(value - wanted) < Math.abs(values[best]! - wanted) ? i : best), 0);
}
