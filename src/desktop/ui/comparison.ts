import type { DesignResult, JoinerMaterial } from "./backend.ts";
import { element } from "./dom.ts";
import { helpButton } from "./help.ts";
import { generalField, joinerShape, sectionsOf, sparConstruction, tailKind, wingspanMm } from "./model.ts";
import type { GeneralField, Section, StabilityLevel, Surface, Variant } from "./model.ts";
import { sectionName, surfaceName } from "./texts.ts";
import type { Texts } from "./texts.ts";

export interface ComparedVariant {
  variant: Variant;
  result: DesignResult;
}

type Format = (value: number, decimals?: number, minDecimals?: number) => string;

export interface ComparisonRow {
  label: string;
  unit: string;
  /** One text per variant, as shown. */
  cells: string[];
  isDifferent: boolean;
}

export interface ComparisonGroup {
  title: string;
  rows: ComparisonRow[];
}

const NO_VALUE = "–";
const LEVELS: StabilityLevel[] = ["safe", "glide", "speed"];
const MATERIALS: JoinerMaterial[] = ["carbon", "glass", "steel"];

/** Inputs and results of the variants, grouped like the views. */
export function compareVariants(variants: ComparedVariant[], t: Texts, format: Format): ComparisonGroup[] {
  const { labels, columns } = t.reports;
  const text = (label: string, unit: string, cellOf: (compared: ComparedVariant) => string | undefined): ComparisonRow => {
    const cells = variants.map((compared) => cellOf(compared) ?? NO_VALUE);
    // Rounded values count, because the user could not see any other difference.
    return { label, unit, cells, isDifferent: new Set(cells).size > 1 };
  };
  const number = (label: string, unit: string, decimals: number, valueOf: (compared: ComparedVariant) => number | undefined) =>
    text(label, unit, (compared) => {
      const value = valueOf(compared);
      return value === undefined ? undefined : format(value, decimals, decimals);
    });
  /** With the decimals that inputs have, so that no entered difference gets lost. */
  const input = (value: number) => format(value, 2);
  const entered = (label: string, unit: string, field: GeneralField) =>
    text(label, unit, ({ variant }) => {
      const value = generalField(variant, field);
      return value === undefined ? undefined : input(value);
    });
  const term = (name: keyof Texts["terms"]) => t.terms[name][0]!;

  /** Root to root, tip to tip, and the breaks in their order. */
  const sectionRows = (surface: Surface): ComparisonRow[] => {
    const breakCount = Math.max(0, ...variants.map(({ variant }) => sectionsOf(variant, surface).length - 2));
    if (variants.every(({ variant }) => sectionsOf(variant, surface).length === 0)) return [];
    const count = breakCount + 2;
    return Array.from({ length: count }, (_, index) => {
      const sectionAt = ({ variant }: ComparedVariant): Section | undefined => {
        const sections = sectionsOf(variant, surface);
        if (index === count - 1) return sections.at(-1);
        return index < sections.length - 1 ? sections[index] : undefined;
      };
      const row = (name: keyof Texts["terms"], unit: string, valueOf: (section: Section) => string | undefined) =>
        text(`${sectionName(t, count, index)}: ${term(name)}`, unit, (compared) => {
          const section = sectionAt(compared);
          return section && valueOf(section);
        });
      const optional = (value: number | undefined) => (value === undefined ? undefined : input(value));
      return [
        ...(index === 0 ? [] : [row("positionMm", "mm", (s) => input(s.positionMm))]),
        row("chordMm", "mm", (s) => input(s.chordMm)),
        ...(index === 0 ? [] : [row("sweepOffsetMm", "mm", (s) => input(s.sweepOffsetMm))]),
        ...(surface === "wing"
          ? [
              row("airfoil", "", (s) => s.airfoil ?? t.blendedAirfoil),
              row("thicknessPercent", "%", (s) => optional(s.thicknessPercent)),
              row("sparWidthMm", "mm", (s) => optional(s.sparWidthMm)),
            ]
          : []),
      ];
    }).flat();
  };

  const indexOf = (key: "allroundIndex" | "thermalIndex" | "speedIndex") => ({ result: { performance } }: ComparedVariant) =>
    performance && performance.points.length > 0 ? performance[key] : undefined;
  const root = ({ result }: ComparedVariant) => result.spar?.stations[0];
  const atRoot = (label: string) => `${t.root}: ${label.replaceAll("\u00ad", "")}`;

  const groups: ComparisonGroup[] = [
    {
      title: t.viewNames.design,
      rows: [
        number(term("wingspanMm"), "mm", 0, ({ variant }) => wingspanMm(variant)),
        entered(term("wingLoadingGPerDm2"), "g/dm²", "wingLoadingGPerDm2"),
        number(term("massWithoutWing"), "g", 0, ({ result }) => result.overview?.massWithoutWingG),
        number(term("massG"), "g", 0, ({ result }) => result.overview?.massG),
        number(term("areaDm2"), "dm²", 1, ({ result }) => result.overview?.areaDm2),
        number(term("aspectRatio"), "", 1, ({ result }) => result.overview?.aspectRatio),
      ],
    },
    { title: t.surfaces.wing, rows: sectionRows("wing") },
    {
      title: [...new Set(variants.map(({ variant }) => surfaceName(t, variant, "horizontalTail")))].join(" / "),
      rows: [
        ...(variants.some(({ variant }) => tailKind(variant) === "v")
          ? [
              entered(term("vTailOpeningAngleDegrees"), "°", "vTailOpeningAngleDegrees"),
              number(t.vTail.horizontalArea, "dm²", 1, ({ result }) => result.stability?.vTail?.horizontalAreaDm2),
              number(t.vTail.verticalArea, "dm²", 1, ({ result }) => result.stability?.vTail?.verticalAreaDm2),
            ]
          : []),
        entered(labels.tailDistance, "mm", "distanceFromWingMm"),
        ...sectionRows("horizontalTail"),
        number(labels.area, "dm²", 1, ({ result }) => result.stability?.tailAreaDm2),
        number(term("tailArm"), "mm", 0, ({ result }) => result.stability?.tailArmMm),
      ],
    },
    {
      title: t.viewNames.centerOfGravity,
      rows: [
        entered(term("staticMarginPercent"), "%", "staticMarginPercent"),
        entered(term("liftCoefficient"), "", "liftCoefficient"),
        ...LEVELS.map((level) => number(`${term("centerOfGravityMm")}: ${t.levels[level]}`, "mm", 0, ({ result }) => result.stability?.centersOfGravityMm[level])),
        number(`${term("centerOfGravityMm")}: ${t.adopted.title}`, "mm", 1, ({ variant }) => variant.design.centerOfGravityMm),
        number(`${term("decalage")}: ${t.adopted.title}`, "°", 1, ({ variant }) => variant.design.decalageDegrees),
        number(term("neutralPointMm"), "mm", 0, ({ result }) => result.stability?.neutralPointMm),
        number(term("meanAerodynamicChord"), "mm", 0, ({ result }) => result.stability?.meanAerodynamicChordMm),
      ],
    },
    {
      title: t.viewNames.performance,
      rows: [
        text(term("bestGlideRatio"), "", ({ result }) => {
          const best = result.overview?.bestGlideRatio;
          return best && `${best.isUncertain ? "≥ " : ""}${format(best.value, 1, 1)}`;
        }),
        number(t.comparison.leastSink, "m/s", 2, ({ result }) => {
          const points = result.performance?.points ?? [];
          return points.length > 0 ? Math.min(...points.map((p) => p.sinkRateMPerS)) : undefined;
        }),
        number(`${term("performanceIndex")}: Allround`, "", 2, indexOf("allroundIndex")),
        number(`${term("performanceIndex")}: ${t.thermal}`, "", 2, indexOf("thermalIndex")),
        number(`${term("performanceIndex")}: Speed`, "", 2, indexOf("speedIndex")),
      ],
    },
    {
      title: t.viewNames.spar,
      rows: [
        text(t.comparison.material, "", ({ variant }) => t.constructions[sparConstruction(variant)]),
        entered(term("sparLiftCoefficient"), "", "sparLiftCoefficient"),
        entered(term("sparSpeedMPerS"), "m/s", "sparSpeedMPerS"),
        number(t.comparison.maxLift, "N", 0, ({ result }) => result.spar?.maxLiftN),
        number(atRoot(term("bendingMoment")), "Nm", 1, (compared) => root(compared)?.bendingMomentNm),
        number(atRoot(columns.cap), "mm", 2, (compared) => root(compared)?.sparCapHeightMm),
        number(atRoot(columns.rovings), "", 0, (compared) => (sparConstruction(compared.variant) === "carbon" ? root(compared)?.rovingCount : undefined)),
        number(atRoot(columns.wall), "mm", 2, (compared) => root(compared)?.shearWebThicknessMm),
      ],
    },
    {
      title: t.viewNames.wingJoiner,
      rows: [
        text(labels.joinerShape, "", ({ variant }) => t.joinerShapes[joinerShape(variant)]),
        ...MATERIALS.map((material) => number(atRoot(t.joinerMaterials[material]), "mm", 1, (compared) => root(compared)?.wingJoiner[material].sizeMm)),
      ],
    },
  ];
  // A row that no variant fills says nothing.
  const filled = groups.map(({ title, rows }) => ({ title, rows: rows.filter(({ cells }) => cells.some((cell) => cell !== NO_VALUE)) }));
  return filled.filter(({ rows }) => rows.length > 0);
}

export interface ComparisonPageState {
  modelName: string;
  variants: ComparedVariant[];
  t: Texts;
  format: Format;
}

export interface ComparisonPageEvents {
  close(): void;
  editVariants(): void;
}

/** Shows the chosen variants of the model side by side. */
export class ComparisonPage {
  readonly #root: HTMLElement;
  readonly #events: ComparisonPageEvents;
  readonly #toolbar = element("header", { className: "toolbar" });
  readonly #choice = element("div", { className: "comparison-choice" });
  readonly #table = element("div", { className: "comparison-table", tabIndex: 0 });
  #state: ComparisonPageState | undefined;
  /** By id. New variants are part of the comparison at once. */
  readonly #leftOut = new Set<string>();
  #hidesSame = false;

  constructor(root: HTMLElement, events: ComparisonPageEvents) {
    this.#root = root;
    this.#events = events;
    this.#toolbar.dataset["tauriDragRegion"] = "";
    root.append(this.#toolbar, this.#choice, this.#table);
    root.addEventListener("keydown", (e) => {
      if (e.key === "Escape") this.#events.close();
    });
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  open(state: ComparisonPageState): void {
    this.#state = state;
    this.#root.hidden = false;
    const { t, modelName } = state;
    const back = element("button", { type: "button", textContent: t.backTo(modelName) });
    back.addEventListener("click", () => this.#events.close());
    const title = element("h1", { textContent: t.comparison.title });
    title.dataset["tauriDragRegion"] = "";
    this.#toolbar.replaceChildren(title, element("span", { className: "spacer" }), back, helpButton(t, "files#compare"));
    this.#renderChoice();
    this.#renderTable();
  }

  close(): void {
    this.#root.hidden = true;
  }

  #renderChoice(): void {
    const { t, variants } = this.#state!;
    const checkbox = (label: string, checked: boolean, change: (isOn: boolean) => void) => {
      const input = element("input", { type: "checkbox", checked });
      input.addEventListener("change", () => {
        change(input.checked);
        this.#renderTable();
      });
      return element("label", {}, input, label);
    };
    this.#choice.hidden = variants.length < 2;
    this.#choice.replaceChildren(
      element(
        "div",
        { className: "comparison-variants", role: "group", ariaLabel: t.comparison.choose },
        ...variants.map(({ variant }, i) =>
          checkbox(nameOf(t, variant, i), !this.#leftOut.has(variant.id), (isOn) => (isOn ? this.#leftOut.delete(variant.id) : this.#leftOut.add(variant.id))),
        ),
      ),
      checkbox(t.comparison.hideSame, this.#hidesSame, (isOn) => (this.#hidesSame = isOn)),
    );
  }

  #renderTable(): void {
    const { t, format, variants } = this.#state!;
    const names = new Map(variants.map(({ variant }, i) => [variant, nameOf(t, variant, i)]));
    const chosen = variants.filter(({ variant }) => !this.#leftOut.has(variant.id));
    if (chosen.length < 2) {
      const isAlone = variants.length < 2;
      const hint = element("div", { className: "comparison-hint" }, element("p", { textContent: isAlone ? t.comparison.onlyOne : t.comparison.chooseTwo }));
      if (isAlone) {
        const add = element("button", { type: "button", className: "primary", textContent: t.comparison.addVariant });
        add.addEventListener("click", () => this.#events.editVariants());
        hint.append(add);
      }
      this.#table.replaceChildren(hint);
      return;
    }
    const groups = compareVariants(chosen, t, format)
      .map(({ title, rows }) => ({ title, rows: this.#hidesSame ? rows.filter((row) => row.isDifferent) : rows }))
      .filter(({ rows }) => rows.length > 0);
    if (groups.length === 0) {
      this.#table.replaceChildren(element("div", { className: "comparison-hint" }, element("p", { textContent: t.comparison.allSame })));
      return;
    }
    const heads = chosen.map(({ variant }) => element("th", { scope: "col", textContent: names.get(variant)!, title: variant.description ?? "" }));
    const bodies = groups.map(({ title, rows }) =>
      element(
        "tbody",
        {},
        element("tr", { className: "group" }, element("th", { scope: "colgroup", colSpan: chosen.length + 1, textContent: title })),
        ...rows.map(({ label, unit, cells, isDifferent }) =>
          element(
            "tr",
            { className: isDifferent ? "different" : "" },
            element("th", { scope: "row" }, label, ...(unit ? [element("small", { textContent: unit })] : [])),
            ...cells.map((textContent) => element("td", { textContent })),
          ),
        ),
      ),
    );
    this.#table.replaceChildren(element("table", {}, element("thead", {}, element("tr", {}, element("td"), ...heads)), ...bodies));
  }
}

function nameOf(t: Texts, variant: Variant, index: number): string {
  return variant.name || `${t.variant} ${index + 1}`;
}
