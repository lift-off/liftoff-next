import type { DesignResult } from "./backend.ts";
import { element } from "./dom.ts";
import { infoButton } from "./help.ts";
import {
  LOAD_CASES,
  generalField,
  generalFieldRange,
  hasSuggestedTail,
  isPanelBreak,
  isStrengthView,
  joinerShape,
  sectionFieldRange,
  sectionsOf,
  sparConstruction,
  surfacesOf,
  tailKind,
  withGeneralField,
  withJoinerShape,
  withSectionField,
  withSparConstruction,
  withTailKind,
} from "./model.ts";
import type { GeneralField, Range, SectionField, Selection, StabilityLevel, Variant, View } from "./model.ts";
import { numberRow } from "./numberrow.ts";
import { sectionName, surfaceName } from "./texts.ts";
import type { Term, Texts } from "./texts.ts";

export interface InspectorState {
  view: View;
  missingAirfoils: string[];
  variant: Variant;
  selection: Selection;
  result: DesignResult | undefined;
  level: StabilityLevel;
  t: Texts;
  format(value: number, decimals?: number): string;
}

export interface InspectorEvents {
  select(selection: Selection): void;
  /** Steps with the same `session` belong to one undo step. */
  change(variant: Variant, session?: string): void;
  selectLevel(level: StabilityLevel): void;
  insertBreak(): void;
  deleteBreak(): void;
  removeAdoptedBalance(): void;
  /** For the selected wing section. */
  chooseAirfoil(): void;
}

interface Field {
  term: Term & (SectionField | GeneralField);
  unit: string;
  step: number;
  value(state: InspectorState): number | undefined;
  range(state: InspectorState): Range;
  apply(state: InspectorState, value: number): Variant;
}

const sectionField = (term: SectionField, unit = "mm"): Field => ({
  term,
  unit,
  step: 1,
  value: ({ variant, selection }) => sectionsOf(variant, selection.surface)[selection.index]?.[term],
  range: ({ variant, selection }) => sectionFieldRange(sectionsOf(variant, selection.surface), selection.index, term),
  apply: ({ variant, selection }, value) => withSectionField(variant, selection, term, value),
});

const general = (term: GeneralField, unit: string, step = 1): Field => ({
  term,
  unit,
  step,
  value: ({ variant }) => generalField(variant, term),
  range: ({ variant }) => generalFieldRange(variant, term),
  apply: ({ variant }, value) => withGeneralField(variant, term, value),
});

const SHAPE_FIELDS = [sectionField("positionMm"), sectionField("chordMm"), sectionField("sweepOffsetMm")];
const WING_FIELDS = [...SHAPE_FIELDS, sectionField("thicknessPercent", "%"), sectionField("sparWidthMm")];
const TAIL_FIELDS = [general("distanceFromWingMm", "mm")];
const V_TAIL_FIELDS = [general("vTailOpeningAngleDegrees", "°"), ...TAIL_FIELDS];
const LEVELS: StabilityLevel[] = ["safe", "glide", "speed"];
const FLIGHT_FIELDS = [general("liftCoefficient", "", 0.1)];

const LIFT_RANGE_FIELDS = [general("lowestLiftCoefficient", "", 0.1), general("highestLiftCoefficient", "", 0.1)];
const SPAR_SECTION_FIELDS = [sectionField("chordMm"), sectionField("thicknessPercent", "%"), sectionField("sparWidthMm")];
const LOAD_FIELDS = [general("sparLiftCoefficient", "", 0.1), general("sparSpeedMPerS", "m/s")];

/** The input area on the right. */
export class Inspector {
  readonly #root: HTMLElement;
  readonly #events: InspectorEvents;
  #state: InspectorState | undefined;
  #layout = "";
  #refreshers: (() => void)[] = [];
  #leavers: (() => void)[] = [];

  constructor(root: HTMLElement, events: InspectorEvents) {
    this.#root = root;
    this.#events = events;
  }

  /** Ends typing, so that the next update also replaces the text in the focused field. */
  endInput(): void {
    for (const leave of this.#leavers) leave();
  }

  update(state: InspectorState): void {
    this.#state = state;
    const { variant, selection, t } = state;
    const counts = surfacesOf(variant).map((surface) => sectionsOf(variant, surface).length);
    const construction = isStrengthView(state.view) ? sparConstruction(variant) : "";
    const layout = [t.section, state.view, construction, tailKind(variant), selection.surface, ...counts].join("|");
    if (layout !== this.#layout) {
      this.#layout = layout;
      this.#build(state);
    }
    for (const refresh of this.#refreshers) refresh();
  }

  #build(state: InspectorState): void {
    this.#refreshers = [];
    this.#leavers = [];
    this.#root.replaceChildren(...(isStrengthView(state.view) ? this.#strengthInputs(state) : this.#flightInputs(state)));
  }

  #strengthInputs({ view, variant, t }: InspectorState): HTMLElement[] {
    const constructions = this.#segments(t.constructions, sparConstruction, withSparConstruction);
    const cases = LOAD_CASES[sparConstruction(variant)].map(({ name, liftCoefficient, speedMPerS }) => {
      const button = element("button", { type: "button" }, t.loadCases[name], element("b", { textContent: `${speedMPerS} m/s` }));
      button.addEventListener("click", () => {
        const withLift = withGeneralField(this.#state!.variant, "sparLiftCoefficient", liftCoefficient);
        this.#events.change(withGeneralField(withLift, "sparSpeedMPerS", speedMPerS));
      });
      this.#refreshers.push(() => {
        const entered = (field: GeneralField) => generalField(this.#state!.variant, field);
        button.ariaPressed = String(entered("sparLiftCoefficient") === liftCoefficient && entered("sparSpeedMPerS") === speedMPerS);
      });
      return button;
    });
    return [
      this.#sectionPicker(),
      this.#group(SPAR_SECTION_FIELDS),
      element("h2", { textContent: t.load }),
      constructions,
      element("div", { className: "levels" }, ...cases),
      this.#group(LOAD_FIELDS),
      ...(view === "wingJoiner"
        ? [element("h2", { textContent: t.viewNames.wingJoiner }), this.#segments(t.joinerShapes, joinerShape, withJoinerShape)]
        : []),
    ];
  }

  #segments<K extends string>(names: Record<K, string>, get: (variant: Variant) => K, set: (variant: Variant, value: K) => Variant): HTMLElement {
    const buttons = (Object.keys(names) as K[]).map((value) => {
      const button = element("button", { type: "button", textContent: names[value] });
      button.addEventListener("click", () => this.#events.change(set(this.#state!.variant, value)));
      this.#refreshers.push(() => (button.ariaPressed = String(get(this.#state!.variant) === value)));
      return button;
    });
    return element("div", { className: "segments", role: "group" }, ...buttons);
  }

  #flightInputs(state: InspectorState): HTMLElement[] {
    const { view, variant, selection, t } = state;
    const isWing = selection.surface === "wing";
    const fields = this.#group(isWing ? WING_FIELDS : SHAPE_FIELDS);
    if (isWing) fields.prepend(this.#airfoilRow());
    const range = [element("h2", { textContent: t.liftRange }), this.#group(LIFT_RANGE_FIELDS)];
    return [
      ...(view === "centerOfGravity" ? range : []),
      this.#sectionPicker(),
      fields,
      this.#breakButtons(t),
      ...(variant.horizontalTail ? this.#tail(state) : []),
      ...(view === "form" ? [] : [element("h2", { textContent: t.flightGroup }), this.#group(FLIGHT_FIELDS)]),
      this.#levelTitle(t),
      this.#levels(),
      this.#adoptedBalance(t),
    ];
  }

  #sectionPicker(): HTMLElement {
    const { variant, view, t } = this.#state!;
    const select = element("select", { ariaLabel: t.section });
    for (const surface of isStrengthView(view) ? (["wing"] as const) : surfacesOf(variant)) {
      const sections = sectionsOf(variant, surface);
      const options = sections.map((_, i) =>
        element("option", { value: `${surface}:${i}`, textContent: sectionName(t, sections.length, i) }),
      );
      select.append(element("optgroup", { label: surfaceName(t, variant, surface) }, ...options));
    }
    const title = element("h2");
    select.addEventListener("change", () => {
      const [surface, index] = select.value.split(":");
      this.#events.select({ surface: surface as Selection["surface"], index: Number(index) });
    });
    this.#refreshers.push(() => {
      const { surface, index } = this.#state!.selection;
      select.value = `${surface}:${index}`;
      title.textContent = surfaceName(t, this.#state!.variant, surface);
    });
    return element("div", { className: "picker" }, title, select);
  }

  #levelTitle(t: Texts): HTMLElement {
    return element("h2", {}, t.terms.stabilityLevel[0]!, infoButton(t, "stabilityLevel"));
  }

  #levels(): HTMLElement {
    const buttons = LEVELS.map((level) => {
      const value = element("b");
      const button = element("button", { type: "button" }, this.#state!.t.levels[level], value);
      button.addEventListener("click", () => this.#events.selectLevel(level));
      this.#refreshers.push(() => {
        const { result, format, level: selected } = this.#state!;
        button.ariaPressed = String(level === selected);
        value.textContent = result?.stability ? `${format(result.stability.centersOfGravityMm[level], 0)} mm` : "–";
      });
      return button;
    });
    return element("div", { className: "levels" }, ...buttons);
  }

  /** What the user adopted from the test flight, beside the levels that Liftoff suggests. */
  #adoptedBalance(t: Texts): HTMLElement {
    const value = element("b");
    const remove = element("button", { type: "button", className: "link", textContent: t.adopted.remove });
    remove.addEventListener("click", () => this.#events.removeAdoptedBalance());
    const caption = element("span", {}, t.adopted.title, infoButton(t, "adoptedBalance"));
    const row = element("div", { className: "row" }, caption, value, element("small", { className: "quiet" }, remove));
    const group = element("div", { className: "group" }, row);
    this.#refreshers.push(() => {
      const { variant, format } = this.#state!;
      const { centerOfGravityMm, decalageDegrees } = variant.design;
      const parts = [
        ...(centerOfGravityMm === undefined ? [] : [`${format(centerOfGravityMm, 1)} mm`]),
        ...(decalageDegrees === undefined ? [] : [`${t.terms.decalage[0]} ${format(decalageDegrees, 1)}°`]),
      ];
      group.hidden = parts.length === 0;
      value.textContent = parts.join(", ");
    });
    return group;
  }

  #breakButtons(t: Texts): HTMLElement {
    const insert = element("button", { type: "button", textContent: t.insertBreak });
    const remove = element("button", { type: "button", textContent: t.deleteBreak });
    insert.addEventListener("click", () => this.#events.insertBreak());
    remove.addEventListener("click", () => this.#events.deleteBreak());
    this.#refreshers.push(() => {
      const { variant, selection } = this.#state!;
      remove.disabled = !isPanelBreak(sectionsOf(variant, selection.surface), selection.index);
    });
    return element("div", { className: "buttons" }, insert, remove);
  }

  #tail({ variant, t }: InspectorState): HTMLElement[] {
    const kinds = this.#segments({ horizontal: t.surfaces.horizontalTail, v: t.surfaces.vTail }, tailKind, withTailKind);
    if (tailKind(variant) === "horizontal") return [this.#tailTitle(t), kinds, this.#group(TAIL_FIELDS)];
    const area = (name: string, valueOf: (result: DesignResult) => number | undefined) => {
      const value = element("b");
      this.#refreshers.push(() => {
        const { result, format } = this.#state!;
        const areaDm2 = result && valueOf(result);
        value.textContent = areaDm2 === undefined ? "–" : `${format(areaDm2, 1)} dm²`;
      });
      return element("div", { className: "row" }, element("span", { textContent: name }), value);
    };
    const areas = element(
      "div",
      { className: "group" },
      area(t.vTail.horizontalArea, ({ stability }) => stability?.vTail?.horizontalAreaDm2),
      area(t.vTail.verticalArea, ({ stability }) => stability?.vTail?.verticalAreaDm2),
      area(t.vTail.recommendedVerticalArea, ({ details }) => details?.verticalTailAreaDm2),
    );
    const tooSteep = element("p", { className: "note", textContent: t.vTail.tooSteep });
    this.#refreshers.push(() => (tooSteep.hidden = !this.#state!.result?.stability?.vTail?.isTooSteep));
    return [this.#tailTitle(t), kinds, this.#group(V_TAIL_FIELDS), areas, tooSteep, element("p", { className: "note", textContent: t.vTail.note })];
  }

  #tailTitle(t: Texts): HTMLElement {
    const tag = element("span", { className: "tag suggested", textContent: t.suggestion, title: t.suggestedTailHint });
    this.#refreshers.push(() => (tag.hidden = !hasSuggestedTail(this.#state!.variant)));
    return element("div", { className: "picker" }, element("h2", { textContent: surfaceName(t, this.#state!.variant, "horizontalTail") }), tag);
  }

  #airfoilRow(): HTMLElement {
    const { t } = this.#state!;
    const name = t.terms.airfoil[0]!;
    const button = element("button", { type: "button", className: "choose" });
    button.addEventListener("click", () => this.#events.chooseAirfoil());
    this.#refreshers.push(() => {
      const { variant, selection, missingAirfoils } = this.#state!;
      const airfoil = variant.wing.sections[selection.index]?.airfoil;
      const isMissing = airfoil !== undefined && missingAirfoils.includes(airfoil);
      const none = isPanelBreak(variant.wing.sections, selection.index) ? t.blendedAirfoil : t.chooseAirfoil;
      button.textContent = isMissing ? t.missingAirfoil(airfoil) : (airfoil ?? none);
      button.title = button.textContent;
      button.ariaLabel = `${name}: ${button.textContent}`;
      button.classList.toggle("problem", isMissing);
    });
    const caption = element("span", {}, name, infoButton(t, "airfoil"));
    return element("div", { className: "row" }, caption, button);
  }

  #group(fields: Field[]): HTMLElement {
    return element("div", { className: "group" }, ...fields.map((field) => this.#row(field)));
  }

  #row(field: Field): HTMLElement {
    const { t } = this.#state!;
    const name = t.terms[field.term][0]!;
    const state = (variant: Variant): InspectorState => ({ ...this.#state!, variant });
    const { row, refresh, leave } = numberRow({
      name,
      unit: field.unit,
      step: field.step,
      decimals: 2,
      caption: element("span", {}, name, infoButton(t, field.term)),
      t,
      format: this.#state!.format,
      source: () => this.#state!.variant,
      value: (variant) => field.value(state(variant)),
      range: (variant) => field.range(state(variant)),
      apply: (variant, value) => field.apply(state(variant), value),
      change: (variant, session) => this.#events.change(variant, session),
    });
    this.#leavers.push(leave);
    this.#refreshers.push(refresh);
    return row;
  }
}
