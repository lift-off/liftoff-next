import type { DesignResult } from "./backend.ts";
import { element, infoButton } from "./dom.ts";
import {
  LOAD_CASES,
  generalField,
  generalFieldRange,
  isPanelBreak,
  isStrengthView,
  joinerShape,
  sectionFieldRange,
  sectionsOf,
  sparConstruction,
  surfacesOf,
  withAirfoil,
  withGeneralField,
  withJoinerShape,
  withSectionField,
  withSparConstruction,
} from "./model.ts";
import type { GeneralField, Range, SectionField, Selection, StabilityLevel, Variant, View } from "./model.ts";
import { parseNumber, sectionName } from "./texts.ts";
import type { Term, Texts } from "./texts.ts";

export interface InspectorState {
  view: View;
  /** Airfoils of the model, without the ones of the library. */
  airfoils: string[];
  missingAirfoils: string[];
  library: string[];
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
  addTail(): void;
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
const LEVELS: StabilityLevel[] = ["safe", "glide", "speed"];
const DESIGN_FIELDS = [
  general("wingLoadingGPerDm2", "g/dm²"),
  general("staticMarginPercent", "%"),
  general("liftCoefficient", "", 0.1),
];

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
  #sessions = 0;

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
    const airfoils = [state.airfoils, state.missingAirfoils].map((names) => names.join());
    const construction = isStrengthView(state.view) ? sparConstruction(variant) : "";
    const layout = [t.section, state.view, construction, selection.surface, ...counts, ...airfoils].join("|");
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

  #flightInputs({ view, variant, selection, t }: InspectorState): HTMLElement[] {
    const isWing = selection.surface === "wing";
    const fields = this.#group(isWing ? WING_FIELDS : SHAPE_FIELDS);
    if (isWing) fields.prepend(this.#airfoilRow());
    const range = [element("h2", { textContent: t.liftRange }), this.#group(LIFT_RANGE_FIELDS)];
    return [
      ...(view === "centerOfGravity" ? range : []),
      this.#sectionPicker(),
      fields,
      this.#breakButtons(t),
      element("h2", { textContent: t.surfaces.horizontalTail }),
      variant.horizontalTail ? this.#group(TAIL_FIELDS) : this.#addTailButton(t),
      element("h2", { textContent: t.designGroup }),
      this.#group(DESIGN_FIELDS),
      this.#levelTitle(t),
      this.#levels(),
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
      select.append(element("optgroup", { label: t.surfaces[surface] }, ...options));
    }
    const title = element("h2");
    select.addEventListener("change", () => {
      const [surface, index] = select.value.split(":");
      this.#events.select({ surface: surface as Selection["surface"], index: Number(index) });
    });
    this.#refreshers.push(() => {
      const { surface, index } = this.#state!.selection;
      select.value = `${surface}:${index}`;
      title.textContent = this.#state!.t.surfaces[surface];
    });
    return element("div", { className: "picker" }, title, select);
  }

  #levelTitle(t: Texts): HTMLElement {
    const [name, explanation] = t.terms.stabilityLevel as [string, string];
    return element("h2", {}, name, infoButton(name, explanation, t.explain(name)));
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

  #addTailButton(t: Texts): HTMLElement {
    const button = element("button", { type: "button", textContent: t.addTail, title: t.addTailHint });
    button.addEventListener("click", () => this.#events.addTail());
    this.#refreshers.push(() => {
      button.disabled = !this.#state!.result?.overview;
    });
    return button;
  }

  #airfoilRow(): HTMLElement {
    const { airfoils, missingAirfoils, library, t } = this.#state!;
    const [name, explanation] = t.terms.airfoil as [string, string];
    const select = element("select", { ariaLabel: name });
    const option = (value: string, textContent = value) => element("option", { value, textContent });
    const group = (label: string, names: string[]) =>
      names.length > 0 ? [element("optgroup", { label }, ...names.map((n) => option(n)))] : [];
    const none = option("");
    select.append(
      none,
      ...missingAirfoils.map((n) => option(n, t.missingAirfoil(n))),
      ...group(t.modelAirfoils, airfoils),
      ...group(t.libraryAirfoils, library),
    );
    select.addEventListener("change", () => {
      const { variant, selection } = this.#state!;
      this.#events.change(withAirfoil(variant, selection.index, select.value || undefined));
    });
    this.#refreshers.push(() => {
      const { variant, selection } = this.#state!;
      const canBlend = isPanelBreak(variant.wing.sections, selection.index);
      none.textContent = canBlend ? t.blendedAirfoil : t.chooseAirfoil;
      none.disabled = !canBlend;
      select.value = variant.wing.sections[selection.index]?.airfoil ?? "";
    });
    const caption = element("span", {}, name, infoButton(name, explanation, t.explain(name)));
    return element("div", { className: "row" }, caption, select);
  }

  #group(fields: Field[]): HTMLElement {
    return element("div", { className: "group" }, ...fields.map((field) => this.#row(field)));
  }

  #row(field: Field): HTMLElement {
    const { t } = this.#state!;
    const [name, explanation] = t.terms[field.term] as [string, string];
    const input = element("input", { type: "text", inputMode: "decimal", autocomplete: "off", ariaLabel: field.unit ? `${name}, ${field.unit}` : name });
    const problem = element("small", { hidden: true });
    let session = "";
    let beforeSession = this.#state!.variant;

    const refresh = () => {
      const state = this.#state!;
      const [min, max] = field.range(state);
      input.disabled = min === max;
      if (session) return;
      const value = field.value(state);
      input.value = value === undefined ? "" : state.format(value, 2);
      input.ariaInvalid = null;
      problem.hidden = true;
    };
    const enter = (value: number | undefined) => {
      const state = this.#state!;
      const [min, max] = field.range(state);
      if (!session) {
        session = `field-${++this.#sessions}`;
        beforeSession = state.variant;
      }
      const valid = value !== undefined && value >= min && value <= max;
      input.ariaInvalid = valid ? null : "true";
      problem.hidden = valid;
      problem.textContent = state.t.range(state.format(min), state.format(max));
      // Without this, typing 9999 would leave 999 or 99 behind.
      this.#events.change(valid ? field.apply(state, value) : beforeSession, session);
    };
    const leave = () => {
      session = "";
      refresh();
    };

    input.addEventListener("input", () => enter(parseNumber(input.value)));
    input.addEventListener("focus", () => input.select());
    // Otherwise WebKit replaces the selection with a cursor when the click ends.
    input.addEventListener("mousedown", (e) => {
      if (document.activeElement === input) return;
      e.preventDefault();
      input.focus();
    });
    input.addEventListener("blur", leave);
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        leave();
        input.select();
      }
      const direction = { ArrowUp: 1, ArrowDown: -1 }[e.key];
      const current = field.value(this.#state!);
      if (!direction || current === undefined) return;
      e.preventDefault();
      const [min, max] = field.range(this.#state!);
      const next = Math.min(max, Math.max(min, Number((current + direction * field.step * (e.shiftKey ? 10 : 1)).toFixed(6))));
      enter(next);
      input.value = this.#state!.format(next, 2);
    });
    this.#leavers.push(leave);
    this.#refreshers.push(refresh);

    const caption = element("span", {}, name, infoButton(name, explanation, t.explain(name)));
    const box = element("span", { className: "field" }, input, element("i", { textContent: field.unit }));
    return element("div", { className: "row" }, caption, box, problem);
  }
}
