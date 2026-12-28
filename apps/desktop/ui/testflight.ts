import { testFlight } from "./backend.ts";
import type { DesignResult, Flight, FlightPoint, StartMode, TestFlightResult, TestFlightSettings } from "./backend.ts";
import { crashScene, nextCrash } from "./crashes.ts";
import type { Crash } from "./crashes.ts";
import { element } from "./dom.ts";
import { infoButton } from "./help.ts";
import type { StabilityLevel, Variant } from "./model.ts";
import { numberRow } from "./numberrow.ts";
import { drawModel, solidOf } from "./solid.ts";
import type { Camera } from "./solid.ts";
import { problemText } from "./texts.ts";
import type { Term, Texts } from "./texts.ts";
import { adviceOf, firstTrial, roundTo, trialRanges, withTrial } from "./trial.ts";
import type { TrialRanges } from "./trial.ts";

export interface TestFlightState {
  /** Of the model. */
  id: number;
  variant: Variant;
  /** `undefined` while Liftoff calculates. */
  result: DesignResult | undefined;
  level: StabilityLevel;
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

export interface TestFlightElements {
  drawing: SVGSVGElement;
  verdict: HTMLElement;
  inputs: HTMLElement;
}

export interface TestFlightEvents {
  adopt(variant: Variant): void;
}

const RANGE_M = 170;
const USUAL_HEIGHT_M = 44;
const MARGIN_PX = { left: 104, right: 40, top: 30, bottom: 34 };
const SMALLEST_STAGE_PX = 150;
const GRID_STEP_M = 2;
const GLIDER_LENGTH_PX = 92;
const GHOST_EVERY_S = 3;
/** Nobody wants to wait for a real glide. */
const SPEED_UP = 2;
/** The sliders send many values. The model starts when they rest. */
const REST_MS = 250;
/** Nearly from the side, so that the wing stays visible. */
const CAMERA: Camera = { turn: Math.PI / 2 - 0.3, tilt: 0.22, isPerspective: false };
/** Flatter, or the near wing would reach into the ground. */
const CRASH_CAMERA: Camera = { turn: Math.PI / 2 - 0.1, tilt: 0.08, isPerspective: false };
/** Of the crash scenes, to each side of the impact. */
const SCENE_REACH_PX = 125;
/** With this height, the scenes have their natural size. */
const SCENE_STAGE_HEIGHT_PX = 420;
const STARTS: StartMode[] = ["glide", "noseDown"];

interface Scale {
  width: number;
  height: number;
  x(distanceM: number): number;
  y(heightM: number): number;
  pxPerM: number;
}

/** Flies the open model. Nothing here changes it until the user adopts the values. */
export class TestFlightView {
  readonly #elements: TestFlightElements;
  readonly #events: TestFlightEvents;
  #state: TestFlightState | undefined;
  /** What the settings belong to. */
  #subject = "";
  #settings: TestFlightSettings | undefined;
  #start: StartMode = "glide";
  #result: TestFlightResult | undefined;
  #isFlying = false;
  #isStale = false;
  #layout = "";
  #refreshers: (() => void)[] = [];
  #leavers: (() => void)[] = [];
  #scale: Scale | undefined;
  #frame = 0;
  #rest: ReturnType<typeof setTimeout> | undefined;
  readonly #crashes: Crash[] = [];

  constructor(elements: TestFlightElements, events: TestFlightEvents) {
    this.#elements = elements;
    this.#events = events;
    new ResizeObserver(() => this.#draw(0)).observe(elements.drawing);
  }

  update(state: TestFlightState): void {
    const isNewText = state.t !== this.#state?.t;
    this.#state = state;
    if (!state.result) return;
    const subject = JSON.stringify([state.id, state.variant, state.level, state.result.stability, state.result.overview]);
    if (subject !== this.#subject) {
      this.#subject = subject;
      this.#settings = firstTrial(state.variant, state.result, state.level, this.#start);
      this.#result = this.#settings ? undefined : { problem: state.result.problem ?? { kind: "other" } };
      this.endInput();
      this.#fly();
    }
    this.#render();
    if (isNewText) this.#draw(0);
  }

  /** Another view is shown. The settings stay. */
  leave(): void {
    this.endInput();
    this.#stop();
  }

  /** Ends typing. */
  endInput(): void {
    for (const leave of this.#leavers) leave();
  }

  #change(settings: TestFlightSettings): void {
    this.#settings = settings;
    this.#start = settings.start;
    this.#stop();
    this.#fly();
    this.#render();
  }

  /** While one flight is calculated, later changes wait and only the last one counts. */
  async #fly(): Promise<void> {
    this.#isStale = true;
    if (this.#isFlying) return;
    this.#isFlying = true;
    while (this.#isStale) {
      this.#isStale = false;
      const [settings, state] = [this.#settings, this.#state!];
      if (!settings) continue;
      const result = await testFlight(state.id, state.variant, settings).catch((): TestFlightResult => ({ problem: { kind: "other" } }));
      if (this.#settings !== settings) continue;
      this.#result = result;
      if (result.flight) this.#settings = { ...settings, decalageDegrees: result.flight.decalageDegrees };
    }
    this.#isFlying = false;
    this.#render();
    this.#draw(REST_MS);
  }

  #render(): void {
    const { t } = this.#state!;
    const hasInputs = this.#settings !== undefined;
    const layout = `${t.testFlight.start}|${hasInputs}`;
    if (layout !== this.#layout) {
      this.#layout = layout;
      this.#build(hasInputs);
    }
    for (const refresh of this.#refreshers) refresh();
    this.#renderVerdict();
  }

  #build(hasInputs: boolean): void {
    this.#refreshers = [];
    this.#leavers = [];
    const { t } = this.#state!;
    if (!hasInputs) {
      this.#elements.inputs.replaceChildren();
      return;
    }
    const button = (textContent: string, className: string, action: () => void, isUseful: () => boolean) => {
      const node = element("button", { type: "button", textContent, className });
      node.addEventListener("click", action);
      this.#refreshers.push(() => (node.disabled = !isUseful()));
      return node;
    };
    const fitting = () => this.#result?.fitting?.decalageDegrees;
    const trial = () => withTrial(this.#state!.variant, this.#settings!, this.#state!.result ?? {});
    this.#elements.inputs.replaceChildren(
      element("h2", {}, t.testFlight.start, infoButton(t, "startMode")),
      this.#startModes(),
      element("h2", { textContent: t.testFlight.settings }),
      element(
        "div",
        { className: "group" },
        this.#row("centerOfGravityMm", "trialCenterOfGravity", "mm", 1, 0.5),
        this.#row("decalageDegrees", "decalage", "°", 0.1, 0.1),
        this.#row("massG", "massG", "g", 10, 10),
      ),
      element(
        "div",
        { className: "buttons column" },
        button(t.testFlight.useFitting, "", () => this.#change({ ...this.#settings!, decalageDegrees: fitting()! }), () => {
          const decalage = fitting();
          return decalage !== undefined && decalage !== this.#settings!.decalageDegrees;
        }),
        button(t.testFlight.again, "", () => this.#draw(0), () => this.#result?.flight !== undefined),
        button(t.testFlight.adopt, "primary", () => this.#events.adopt(trial()), () => this.#state!.result !== undefined && trial() !== this.#state!.variant),
      ),
      element("p", { className: "note", textContent: t.testFlight.adoptNote }),
    );
  }

  #startModes(): HTMLElement {
    const { t } = this.#state!;
    const buttons = STARTS.map((start) => {
      const button = element("button", { type: "button", textContent: t.testFlight.starts[start] });
      button.addEventListener("click", () => this.#change({ ...this.#settings!, start }));
      this.#refreshers.push(() => (button.ariaPressed = String(this.#settings!.start === start)));
      return button;
    });
    return element("div", { className: "segments", role: "group", ariaLabel: t.testFlight.start }, ...buttons);
  }

  #row(field: keyof TrialRanges, term: Term, unit: string, step: number, sliderStep: number): HTMLElement {
    const { t, format } = this.#state!;
    const name = t.terms[term][0]!;
    const ranges = () => trialRanges(this.#settings!, this.#state!.result ?? {});
    const { row, refresh, leave } = numberRow<TestFlightSettings>({
      name,
      unit,
      step,
      decimals: field === "massG" ? 0 : 1,
      caption: element("span", {}, name, infoButton(t, term)),
      t,
      format,
      source: () => this.#settings!,
      value: (settings) => settings[field],
      range: () => EXACT_RANGES[field],
      apply: (settings, value) => ({ ...settings, [field]: roundTo(value, field === "massG" ? 0 : 1) }),
      change: (settings) => this.#change(settings),
    });
    const slider = element("input", { type: "range", step: String(sliderStep), ariaLabel: name });
    let isHeld = false;
    slider.addEventListener("input", () => {
      isHeld = true;
      leave();
      this.#change({ ...this.#settings!, [field]: Number(slider.value) });
    });
    slider.addEventListener("change", () => (isHeld = false));
    this.#leavers.push(leave);
    this.#refreshers.push(refresh, () => {
      const value = this.#settings![field];
      // The scale must not move under the finger.
      if (isHeld || value === undefined) return;
      const [min, max] = ranges()[field];
      Object.assign(slider, { min: String(min), max: String(max), value: String(value) });
    });
    row.append(slider);
    return row;
  }

  #renderVerdict(): void {
    const { t, format } = this.#state!;
    const { flight, problem } = this.#result ?? {};
    const root = this.#elements.verdict;
    if (problem) root.replaceChildren(element("p", { className: "problem", textContent: problemText(t, problem, format) }));
    if (!flight) return;
    const isGood = flight.verdict === "calm" || flight.verdict === "recovers";
    const facts = this.#facts(flight);
    root.replaceChildren(
      element(
        "div",
        {},
        element("h2", { className: isGood ? "" : "problem", textContent: t.testFlight.verdicts[flight.verdict] }),
        ...adviceOf(t, format, { ...this.#result, flight }).map((textContent) => element("p", { textContent })),
        element("p", { className: "note" }, t.testFlight.approximation),
      ),
      element(
        "dl",
        {},
        ...facts.map(([term, value]) => element("div", {}, element("dt", {}, t.terms[term][0]!, infoButton(t, term)), element("dd", { textContent: value }))),
      ),
    );
  }

  #facts({ trim, staticMarginPercent }: Flight): [Term, string][] {
    const { format, result } = this.#state!;
    const number = (value: number | undefined, decimals: number, unit = "") =>
      value === undefined ? "–" : `${format(value, decimals, decimals)}${unit && ` ${unit}`}`;
    return [
      ["speed", number(trim?.speedMPerS, 1)],
      ["glideRatio", number(trim?.glideRatio, 1)],
      ["sinkRate", number(trim?.sinkRateMPerS, 2)],
      ["trimLift", number(trim?.liftCoefficient, 2)],
      ["neutralPointMm", number(result?.stability?.neutralPointMm, 0, "mm")],
      ["flightMargin", number(staticMarginPercent, 1, "%")],
    ];
  }

  #stop(): void {
    clearTimeout(this.#rest);
    cancelAnimationFrame(this.#frame);
    this.#elements.drawing.querySelector(".scene")?.replaceChildren();
  }

  /** Draws the whole flight at once. The model starts after `restMs`. */
  #draw(restMs: number): void {
    this.#stop();
    const { drawing } = this.#elements;
    const { width, height } = drawing.getBoundingClientRect();
    if (width < SMALLEST_STAGE_PX || height < SMALLEST_STAGE_PX || !this.#state) return;
    const { t, variant, format } = this.#state;
    drawing.setAttribute("viewBox", `0 0 ${width} ${height}`);
    const { flight, fitting } = this.#result ?? {};
    const scale = scaleOf(width, height, [...(flight?.points ?? []), ...(fitting?.points ?? [])]);
    this.#scale = scale;
    const ground = round(scale.y(0));
    const fitText = fitting && t.testFlight.fittingPath(`${format(fitting.decalageDegrees, 1, 1)}°`);
    const isFitting = fitting !== undefined && fitting.decalageDegrees === flight?.decalageDegrees;
    const glider = gliderOf(variant, this.#settings?.centerOfGravityMm ?? 0);
    drawing.innerHTML = `
      <defs>
        ${gridPattern("flight-minor", scale, GRID_STEP_M)}${gridPattern("flight-major", scale, GRID_STEP_M * 5)}
        <g id="flight-glider">${glider.markup}</g>
      </defs>
      <rect class="grid" width="${width}" height="${height}" fill="url(#flight-minor)"/><rect class="grid" width="${width}" height="${height}" fill="url(#flight-major)"/>
      ${axes(scale)}
      <path class="ground" d="M0 ${ground}H${width}"/>
      ${fitting && !isFitting ? `<path class="fitting" d="${pathOf(fitting.points, scale)}"/>` : ""}
      ${flight ? `<path class="path" d="${pathOf(flight.points, scale)}"/><path class="stalled" d="${stalledPath(flight.points, scale)}"/>` : ""}
      <g class="ghosts">${flight ? ghosts(flight.points, scale) : ""}</g>
      <use class="glider" href="#flight-glider"/>
      <g class="scene"></g>
      ${fitting && !isFitting ? `<path class="fitting" d="M${MARGIN_PX.left} 15h26"/><text x="${MARGIN_PX.left + 32}" y="19">${fitText}</text>` : ""}
      ${flight?.points.some((p) => p.isStalled) ? `<path class="stalled" d="M${width - 24} 15h-26"/><text x="${width - 56}" y="19" text-anchor="end">${t.testFlight.stalledPath}</text>` : ""}`;
    drawing.ariaLabel = flight ? `${t.testFlight.drawing} ${t.testFlight.verdicts[flight.verdict]}` : t.testFlight.drawing;
    const model = drawing.querySelector<SVGUseElement>(".glider")!;
    if (!flight) {
      model.remove();
      return;
    }
    const { points } = flight;
    this.#place(model, points[0]!);
    const land = () => {
      this.#place(model, points.at(-1)!);
      if (flight.isCrash) this.#crash(model, points.at(-1)!, glider.noseMarkup);
    };
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) land();
    else this.#rest = setTimeout(() => this.#animate(model, points, land), restMs);
  }

  #animate(model: SVGUseElement, points: FlightPoint[], land: () => void): void {
    let begin: number | undefined;
    let next = 1;
    const step = (now: number) => {
      begin ??= now;
      const time = ((now - begin) / 1000) * SPEED_UP;
      while (next < points.length && points[next]!.timeS <= time) next++;
      if (next >= points.length) {
        land();
        return;
      }
      const [from, to] = [points[next - 1]!, points[next]!];
      const share = (time - from.timeS) / (to.timeS - from.timeS);
      const mix = (key: "distanceM" | "heightM" | "pitchDegrees") => from[key] + (to[key] - from[key]) * share;
      this.#place(model, { ...from, distanceM: mix("distanceM"), heightM: mix("heightM"), pitchDegrees: mix("pitchDegrees") });
      this.#frame = requestAnimationFrame(step);
    };
    this.#frame = requestAnimationFrame(step);
  }

  #place(model: SVGUseElement, point: FlightPoint): void {
    model.setAttribute("transform", placed(point, this.#scale!));
  }

  #crash(model: SVGUseElement, { distanceM }: FlightPoint, noseMarkup: string): void {
    const crash = nextCrash(this.#crashes, Math.random);
    this.#crashes.push(crash);
    model.remove();
    const { width, height, x, y } = this.#scale!;
    const size = Math.max(1, Math.min(1.5, height / SCENE_STAGE_HEIGHT_PX));
    const reach = SCENE_REACH_PX * size;
    const at = Math.max(reach, Math.min(width - reach, x(distanceM)));
    const scene = this.#elements.drawing.querySelector(".scene")!;
    scene.setAttribute("transform", `translate(${round(at)} ${round(y(0))}) scale(${size})`);
    scene.innerHTML = crashScene(crash, { glider: noseMarkup, side: at > width / 2 ? -1 : 1, labels: this.#state!.t.testFlight.crash });
  }
}

const EXACT_RANGES: TrialRanges = {
  centerOfGravityMm: [-1000, 5000],
  decalageDegrees: [-15, 15],
  massG: [10, 100000],
};

function scaleOf(width: number, height: number, points: FlightPoint[]): Scale {
  const firstM = Math.min(0, ...points.map((p) => p.distanceM));
  const highestM = Math.max(USUAL_HEIGHT_M, ...points.map((p) => p.heightM + 2));
  const { left, right, top, bottom } = MARGIN_PX;
  const pxPerM = Math.min((width - left - right) / (RANGE_M - firstM), (height - top - bottom) / highestM);
  const originX = left + ((width - left - right) - (RANGE_M - firstM) * pxPerM) / 2 - firstM * pxPerM;
  const originY = height - bottom;
  return { width, height, pxPerM, x: (m) => originX + m * pxPerM, y: (m) => originY - m * pxPerM };
}

function gridPattern(id: string, { x, y, pxPerM }: Scale, stepM: number): string {
  const size = stepM * pxPerM;
  return `<pattern id="${id}" x="${x(0)}" y="${y(0)}" width="${size}" height="${size}" patternUnits="userSpaceOnUse"><path d="M${size} 0H0V${size}"/></pattern>`;
}

function axes({ width, x, y }: Scale): string {
  const along = [0, 50, 100, 150].filter((m) => x(m) < width - 20).map((m) => `<text class="soft" x="${round(x(m))}" y="${round(y(0) + 20)}" text-anchor="middle">${m} m</text>`);
  const up = [10, 20, 30, 40].map((m) => `<text class="soft" x="8" y="${round(y(m) + 4)}">${m} m</text>`);
  return [...along, ...up].join("");
}

function pathOf(points: FlightPoint[], { x, y }: Scale): string {
  return `M${points.map((p) => `${round(x(p.distanceM))} ${round(y(p.heightM))}`).join("L")}`;
}

function stalledPath(points: FlightPoint[], scale: Scale): string {
  const pairs = points.slice(1).flatMap((point, i) => (point.isStalled || points[i]!.isStalled ? [pathOf([points[i]!, point], scale)] : []));
  return pairs.join("");
}

function ghosts(points: FlightPoint[], scale: Scale): string {
  let next = 0;
  return points
    .filter(({ timeS }) => {
      if (timeS < next - 1e-6) return false;
      next += GHOST_EVERY_S;
      return true;
    })
    .map((point) => `<use href="#flight-glider" transform="${placed(point, scale)}"/>`)
    .join("");
}

function placed({ distanceM, heightM, pitchDegrees }: FlightPoint, { x, y }: Scale): string {
  return `translate(${round(x(distanceM))} ${round(y(heightM))}) rotate(${round(-pitchDegrees)})`;
}

/** The model from the side, with its center of gravity at the origin, and once more with its nose there. */
function gliderOf(variant: Variant, centerOfGravityMm: number): { markup: string; noseMarkup: string } {
  const solid = solidOf(variant);
  const pxPerMm = GLIDER_LENGTH_PX / (solid.endMm - solid.noseMm);
  const at = (mm: number, camera: Camera) => drawModel(solid, camera, { x: mm * pxPerMm * Math.sin(camera.turn), y: 0, pxPerMm });
  return { markup: at(centerOfGravityMm, CAMERA), noseMarkup: at(solid.noseMm, CRASH_CAMERA) };
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}
