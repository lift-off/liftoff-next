import type { DesignResult, Problem } from "./backend.ts";
import { element } from "./dom.ts";
import { infoButton } from "./help.ts";
import {
  aspectRatio,
  generalField,
  generalFieldRange,
  hasSuggestedTail,
  isRoughWing,
  sectionFieldRange,
  wingspanMm,
  withAspectRatio,
  withGeneralField,
  withMassWithoutWing,
  withRoughSection,
  withSuggestedStaticMargin,
  withSuggestedTailArm,
  withTailArm,
  withWingspan,
} from "./model.ts";
import type { GeneralField, Range, SectionField, StabilityLevel, Variant, View } from "./model.ts";
import { numberRow } from "./numberrow.ts";
import type { NumberRow } from "./numberrow.ts";
import { problemText } from "./texts.ts";
import type { Term, Texts } from "./texts.ts";

const MASS_RANGE: Range = [50, 50_000];
/** Up to here, the user can enter every section in this view. */
const MAX_SECTIONS = 3;

export interface QuickDesignState {
  variant: Variant;
  result: DesignResult | undefined;
  level: StabilityLevel;
  missingAirfoils: string[];
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

/** `tail` is the horizontal tail in the form view. */
export type Step = View | "tail" | "reports";

export interface QuickDesignEvents {
  change(variant: Variant, session?: string): void;
  /** For the whole wing. */
  chooseAirfoil(): void;
  toggleBreak(): void;
  suggestTail(): void;
  go(step: Step): void;
}

interface QuickField {
  name: string;
  term: Term;
  unit: string;
  step: number;
  decimals?: number;
  range(variant: Variant): Range;
  value(variant: Variant): number | undefined;
  apply(variant: Variant, value: number): Variant;
  /** Only for values that Liftoff can suggest. */
  suggestion?: { isUsed(variant: Variant): boolean; use(variant: Variant): Variant };
}

interface StepCard {
  step: Step;
  title: string;
  /** `rough` is a first guess, `todo` needs the user. */
  state: "rough" | "done" | "todo" | "none";
  label: string;
  text: string;
  link: string;
}

/** The first view: a rough model from a few numbers, and the way to a complete one. */
export class QuickDesign {
  readonly #inputs: HTMLElement;
  readonly #steps: HTMLElement;
  readonly #events: QuickDesignEvents;
  #state: QuickDesignState | undefined;
  #layout = "";
  #shownSteps = "";
  #rows: NumberRow[] = [];
  #refreshers: (() => void)[] = [];
  #showsMore = false;

  constructor(inputs: HTMLElement, steps: HTMLElement, events: QuickDesignEvents) {
    this.#inputs = inputs;
    this.#steps = steps;
    this.#events = events;
  }

  endInput(): void {
    for (const { leave } of this.#rows) leave();
  }

  update(state: QuickDesignState): void {
    this.#state = state;
    const { variant, t } = state;
    const layout = [t.section, variant.wing.sections.length, hasOwnTail(variant)].join("|");
    if (layout !== this.#layout) {
      this.#layout = layout;
      this.#build();
    }
    for (const refresh of this.#refreshers) refresh();
    this.#updateSteps();
  }

  #build(): void {
    this.#rows = [];
    this.#refreshers = [];
    const { variant, t } = this.#state!;
    const count = variant.wing.sections.length;
    const title = (textContent: string) => element("h2", { textContent });
    const group = (...rows: HTMLElement[]) => element("div", { className: "group" }, ...rows);
    const row = (field: QuickField) => this.#row(field);
    const chord = (index: number, name: string) => row(this.#sectionField(index, "chordMm", t.quick.chordAt(name)));

    const wingTitle = element("div", { className: "picker" }, title(t.surfaces.wing));
    const wing = [this.#airfoilRow(), chord(0, t.root)];
    if (count <= MAX_SECTIONS) {
      const toggle = element("button", { type: "button", className: "link", textContent: count === 2 ? t.insertBreak : t.quick.removeBreak });
      toggle.addEventListener("click", () => this.#events.toggleBreak());
      wingTitle.append(toggle);
      if (count === MAX_SECTIONS) wing.push(row(this.#sectionField(1, "positionMm", t.quick.breakAt)), chord(1, t.quick.break));
    } else {
      wing.push(element("div", { className: "row note" }, t.quick.moreBreaks(count - 2)));
    }
    wing.push(chord(count - 1, t.tip));

    const more = element(
      "details",
      { className: "more-values", open: this.#showsMore },
      element("summary", { textContent: t.quick.moreValues }),
      group(
        row(this.#staticMargin()),
        row(this.#general("liftCoefficient", "", 0.1, 2)),
        // The arm only sets the place and size of the suggested tail.
        ...(hasOwnTail(variant) ? [] : [row(this.#tailArm())]),
      ),
    );
    more.addEventListener("toggle", () => (this.#showsMore = more.open));
    this.#inputs.replaceChildren(
      title(t.quick.size),
      group(row(this.#wingspan()), row(this.#aspectRatio()), row(this.#mass()), row(this.#wingLoading())),
      wingTitle,
      group(...wing),
      more,
    );
  }

  #term(term: Term): { term: Term; name: string } {
    return { term, name: this.#state!.t.terms[term][0]! };
  }

  #general(field: GeneralField & Term, unit: string, step: number, decimals: number): QuickField {
    return {
      ...this.#term(field),
      unit,
      step,
      decimals,
      range: (v) => generalFieldRange(v, field),
      value: (v) => generalField(v, field),
      apply: (v, value) => withGeneralField(v, field, value),
    };
  }

  #sectionField(index: number, term: SectionField, name: string): QuickField {
    return {
      name,
      term,
      unit: "mm",
      step: term === "positionMm" ? 10 : 1,
      range: (v) => sectionFieldRange(v.wing.sections, index, term),
      value: (v) => v.wing.sections[index]?.[term],
      apply: (v, value) => withRoughSection(v, index, { [term]: value }),
    };
  }

  #wingspan(): QuickField {
    return { ...this.#term("wingspanMm"), unit: "mm", step: 50, range: () => [500, 10_000], value: wingspanMm, apply: withWingspan };
  }

  #aspectRatio(): QuickField {
    return { ...this.#term("aspectRatio"), unit: "", step: 0.5, decimals: 1, range: () => [4, 40], value: aspectRatio, apply: withAspectRatio };
  }

  /** Follows from the wing loading if the user entered that one. */
  #massWithoutWing(variant: Variant): number | undefined {
    const { massWithoutWingG, isWingLoadingSuggested } = variant.design;
    if (isWingLoadingSuggested) return massWithoutWingG;
    const { result } = this.#state!;
    return result?.overview && Math.round(result.overview.massWithoutWingG);
  }

  #mass(): QuickField {
    return {
      ...this.#term("massWithoutWing"),
      unit: "g",
      step: 50,
      range: () => MASS_RANGE,
      value: (v) => this.#massWithoutWing(v),
      apply: withMassWithoutWing,
    };
  }

  #wingLoading(): QuickField {
    return {
      ...this.#general("wingLoadingGPerDm2", "g/dm²", 1, 1),
      suggestion: {
        isUsed: ({ design }) => design.isWingLoadingSuggested === true,
        use: (v) => withMassWithoutWing(v, Math.max(MASS_RANGE[0], this.#massWithoutWing(v) ?? 0)),
      },
    };
  }

  #staticMargin(): QuickField {
    return {
      ...this.#general("staticMarginPercent", "%", 1, 1),
      suggestion: {
        isUsed: ({ design }) => design.isStaticMarginSuggested === true,
        use: withSuggestedStaticMargin,
      },
    };
  }

  #tailArm(): QuickField {
    return {
      ...this.#term("tailArm"),
      unit: "mm",
      step: 10,
      range: () => [100, 5000],
      value: ({ design }) => design.tailArmMm ?? this.#state!.result?.details?.tailArmMm,
      apply: withTailArm,
      suggestion: { isUsed: ({ design }) => design.tailArmMm === undefined, use: withSuggestedTailArm },
    };
  }

  #row(field: QuickField): HTMLElement {
    const { t, format } = this.#state!;
    const caption = element("span", {}, field.name, infoButton(t, field.term));
    const variant = () => this.#state!.variant;
    const number = numberRow({
      ...field,
      decimals: field.decimals ?? 0,
      caption,
      t,
      format,
      variant,
      change: (changed, session) => this.#events.change(changed, session),
    });
    const { suggestion } = field;
    if (suggestion) {
      const tag = element("button", { type: "button", className: "tag" });
      tag.addEventListener("click", () => this.#events.change(suggestion.use(variant())));
      caption.append(element("br"), tag);
      this.#refreshers.push(() => {
        const isUsed = suggestion.isUsed(variant());
        tag.textContent = isUsed ? t.suggestion : t.quick.useSuggestion;
        tag.title = isUsed ? t.quick.suggestionHint : t.quick.ownValueHint;
        tag.disabled = isUsed;
        number.input.classList.toggle("suggested", isUsed);
      });
    }
    this.#rows.push(number);
    this.#refreshers.push(number.refresh);
    return number.row;
  }

  #airfoilRow(): HTMLElement {
    const { t } = this.#state!;
    const [name] = t.terms.airfoil;
    const button = element("button", { type: "button", className: "choose" });
    button.addEventListener("click", () => this.#events.chooseAirfoil());
    const thickness = element("small", { className: "quiet" });
    this.#refreshers.push(() => {
      const { variant, result, missingAirfoils, format } = this.#state!;
      const { sections } = variant.wing;
      const used = [...new Set(sections.flatMap(({ airfoil }) => airfoil ?? []))];
      const isMissing = used.some((airfoil) => missingAirfoils.includes(airfoil));
      const text = (airfoil: string) => (missingAirfoils.includes(airfoil) ? t.missingAirfoil(airfoil) : airfoil);
      button.textContent = used.length === 0 ? t.chooseAirfoil : used.map(text).join(" / ");
      button.title = button.textContent;
      button.ariaLabel = `${name}: ${button.textContent}`;
      button.classList.toggle("problem", isMissing);
      const percent = sections[0]!.thicknessPercent;
      thickness.textContent = percent === undefined ? "" : t.thickness(format(percent, 1));
      const usual = result?.overview?.usualAirfoilThicknessPercent;
      thickness.title = usual === undefined ? "" : t.quick.usualThickness(format(usual, 0));
    });
    return element("div", { className: "row" }, element("span", {}, name!, infoButton(t, "airfoil")), button, thickness);
  }

  #updateSteps(): void {
    const { variant, t } = this.#state!;
    const cards = this.#stepCards();
    const canSuggestTail = hasOwnTail(variant);
    // Rebuilding would take the focus and lose a click that has just begun.
    const shown = JSON.stringify([cards, canSuggestTail, t.quick.steps]);
    if (shown === this.#shownSteps) return;
    this.#shownSteps = shown;
    const list = element("div", { className: "steps" }, ...cards.map((card) => this.#card(card)));
    this.#steps.replaceChildren(element("h2", { textContent: t.quick.steps }), list);
    if (!canSuggestTail) return;
    const again = element("button", { type: "button", className: "link", textContent: t.quick.suggestTail });
    again.addEventListener("click", () => this.#events.suggestTail());
    this.#steps.append(again);
  }

  #card({ step, title, state, label, text, link }: StepCard): HTMLElement {
    const button = element(
      "button",
      { type: "button", className: `step ${state}` },
      element("b", { textContent: title }),
      element("small", { textContent: label }),
      element("span", { textContent: text }),
      element("em", { textContent: `${link} ›` }),
    );
    button.addEventListener("click", () => this.#events.go(step));
    return button;
  }

  #stepCards(): StepCard[] {
    const { variant, result, level, t, format } = this.#state!;
    const { states, texts, links } = t.quick;
    const mm = (value: number) => format(value, 0);
    const breaks = variant.wing.sections.length - 2;
    const isRough = isRoughWing(variant);
    const tail = variant.horizontalTail;
    const isSuggested = hasSuggestedTail(variant);
    const stability = result?.stability;
    const center = stability?.centersOfGravityMm[level];
    const isStable = stability !== undefined && stability.centersOfGravityMm[level] < stability.neutralPointMm;
    const problem = (found: Problem | undefined) => ({
      state: "todo" as const,
      label: found?.kind.startsWith("missing") === false ? states.check : states.missing,
      text: found?.kind === "missingSparWidth" ? texts.enterSparWidth : found ? problemText(t, found, format) : "–",
    });
    const done = (text: string) => ({ state: "done" as const, label: states.calculated, text });
    const strength = (text: string) => (result?.spar ? done(text) : problem(result?.sparProblem));
    return [
      {
        step: "form",
        title: t.viewNames.form,
        state: isRough ? "rough" : "done",
        label: isRough ? states.rough : states.refined,
        text: isRough ? texts.roughWing(breaks) : texts.wing(breaks),
        link: links.form,
      },
      {
        step: "tail",
        title: t.surfaces.horizontalTail,
        state: isSuggested ? "rough" : tail ? "done" : "todo",
        label: isSuggested ? t.suggestion : tail ? states.decided : states.missing,
        text: tail ? `${mm(2 * tail.sections.at(-1)!.positionMm)} × ${mm(tail.sections[0]!.chordMm)} mm` : "–",
        link: links.tail,
      },
      {
        step: "centerOfGravity",
        title: t.viewNames.centerOfGravity,
        ...(center === undefined ? problem(result?.problem) : done(texts.centerOfGravity(mm(center), t.levels[level]))),
        ...(center === undefined || isStable ? {} : { state: "todo" as const, label: states.check }),
        link: links.centerOfGravity,
      },
      { step: "spar", title: t.viewNames.spar, ...strength(texts.spar), link: links.spar },
      { step: "wingJoiner", title: t.viewNames.wingJoiner, ...strength(texts.wingJoiner), link: links.wingJoiner },
      { step: "reports", title: t.reports.title, state: "none", label: "", text: texts.reports, link: links.reports },
    ];
  }
}

function hasOwnTail(variant: Variant): boolean {
  return variant.horizontalTail !== undefined && !hasSuggestedTail(variant);
}
