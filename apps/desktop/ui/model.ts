export interface Section {
  positionMm: number;
  chordMm: number;
  sweepOffsetMm: number;
  /** The file has no offset here, so the backend filled in one that keeps the quarter-chord line straight. */
  isSweepOffsetDerived?: boolean;
  /** Without one, the airfoil is blended between the neighbors. */
  airfoil?: string;
  thicknessPercent?: number;
  sparWidthMm?: number;
}

export interface HorizontalTail {
  distanceFromWingMm: number;
  sections: Section[];
}

/** Imported variants may lack a tail and inputs. */
export interface Variant {
  id: string;
  name: string;
  wing: { sections: Section[] };
  horizontalTail?: HorizontalTail;
  design: { wingLoadingGPerDm2?: number; staticMarginPercent?: number; liftCoefficient?: number };
}

export type Surface = "wing" | "horizontalTail";

export interface Selection {
  surface: Surface;
  index: number;
}

export type SectionField =
  | "positionMm"
  | "chordMm"
  | "sweepOffsetMm"
  | "thicknessPercent"
  | "sparWidthMm";

export type GeneralField = "distanceFromWingMm" | "wingLoadingGPerDm2" | "staticMarginPercent" | "liftCoefficient";

/** How far back the center of gravity lies, from docile to fast. */
export type StabilityLevel = "safe" | "glide" | "speed";

/** Lowest and highest allowed value. */
export type Range = readonly [number, number];

/** What the pointer holds. `leadingEdge` moves the whole section, `trailingEdge` changes position and chord. */
export interface DragTarget {
  part: "leadingEdge" | "trailingEdge" | "panel";
  surface: Surface;
  /** The section, or the outer section of a panel. */
  index: number;
}

const MIN_PANEL_WIDTH_MM = 5;
const MAX_POSITION_MM = 5000;
const CHORD_RANGE: Range = [10, 1000];
const SWEEP_RANGE: Range = [-1000, 1000];
const TAIL_DISTANCE_RANGE: Range = [0, 5000];

export function sectionFieldRange(sections: Section[], index: number, field: SectionField): Range {
  switch (field) {
    case "positionMm":
      return index === 0
        ? [0, 0]
        : [
            sections[index - 1]!.positionMm + MIN_PANEL_WIDTH_MM,
            (sections[index + 1]?.positionMm ?? MAX_POSITION_MM + MIN_PANEL_WIDTH_MM) - MIN_PANEL_WIDTH_MM,
          ];
    case "chordMm":
      return CHORD_RANGE;
    case "sweepOffsetMm":
      return index === 0 ? [0, 0] : SWEEP_RANGE;
    case "thicknessPercent":
      return [1, 30];
    case "sparWidthMm":
      return [1, 200];
  }
}

export function generalFieldRange(field: GeneralField): Range {
  switch (field) {
    case "distanceFromWingMm":
      return TAIL_DISTANCE_RANGE;
    case "wingLoadingGPerDm2":
      return [1, 300];
    case "staticMarginPercent":
      return [1, 30];
    case "liftCoefficient":
      return [0.1, 1.2];
  }
}

export function generalField(variant: Variant, field: GeneralField): number | undefined {
  return field === "distanceFromWingMm" ? variant.horizontalTail?.distanceFromWingMm : variant.design[field];
}

export function withGeneralField(variant: Variant, field: GeneralField, value: number): Variant {
  if (field !== "distanceFromWingMm") return { ...variant, design: { ...variant.design, [field]: value } };
  const tail = variant.horizontalTail;
  return tail ? { ...variant, horizontalTail: { ...tail, distanceFromWingMm: value } } : variant;
}

/** The surfaces that the variant has. */
export function surfacesOf(variant: Variant): Surface[] {
  return variant.horizontalTail ? ["wing", "horizontalTail"] : ["wing"];
}

/** Empty if the variant has no such surface. */
export function sectionsOf(variant: Variant, surface: Surface): Section[] {
  return variant[surface]?.sections ?? [];
}

/** For a new shape. Derived sweep offsets become entered ones, because the old rule no longer gives them. */
export function withSections(variant: Variant, surface: Surface, sections: Section[]): Variant {
  return withSectionList(variant, surface, sections.map(({ isSweepOffsetDerived, ...section }) => section));
}

function withSectionList(variant: Variant, surface: Surface, sections: Section[]): Variant {
  return { ...variant, [surface]: { ...variant[surface], sections } };
}

export function withSectionField(
  variant: Variant,
  { surface, index }: Selection,
  field: SectionField,
  value: number,
): Variant {
  const sections = sectionsOf(variant, surface).map((s, i) => (i === index ? { ...s, [field]: value } : s));
  const isShape = field === "positionMm" || field === "chordMm" || field === "sweepOffsetMm";
  return isShape ? withSections(variant, surface, sections) : withSectionList(variant, surface, sections);
}

/** `undefined` means blended between the neighbors. */
export function withAirfoil(variant: Variant, index: number, airfoil: string | undefined): Variant {
  const sections = variant.wing.sections.map((section, i) => {
    if (i !== index) return section;
    const { airfoil: _, ...rest } = section;
    return airfoil === undefined ? rest : { ...rest, airfoil };
  });
  return withSectionList(variant, "wing", sections);
}

export function isPanelBreak(sections: Section[], index: number): boolean {
  return index > 0 && index < sections.length - 1;
}

export function withoutPanelBreak(variant: Variant, { surface, index }: Selection): Variant {
  const sections = sectionsOf(variant, surface);
  return isPanelBreak(sections, index)
    ? withSections(variant, surface, sections.filter((_, i) => i !== index))
    : variant;
}

export function centerOfWidestPanelMm(sections: Section[]): number {
  let center = 0;
  let widest = 0;
  for (let i = 1; i < sections.length; i++) {
    const inner = sections[i - 1]!.positionMm;
    const outer = sections[i]!.positionMm;
    if (outer - inner > widest) {
      widest = outer - inner;
      center = Math.round((inner + outer) / 2);
    }
  }
  return center;
}

/**
 * Moves the target by a distance measured from `start`, the variant when the drag began.
 * Moved values snap to whole millimeters and stay in range.
 */
export function dragged(start: Variant, target: DragTarget, spanwiseMm: number, chordwiseMm: number): Variant {
  const { part, surface, index } = target;
  if (Math.round(spanwiseMm) === 0 && Math.round(chordwiseMm) === 0) return start;
  const tail = surface === "horizontalTail" ? start.horizontalTail : undefined;
  if (tail && (part === "panel" || (part === "leadingEdge" && index === 0))) {
    const distance = moved(tail.distanceFromWingMm, chordwiseMm, TAIL_DISTANCE_RANGE);
    return withGeneralField(start, "distanceFromWingMm", distance);
  }

  const sections = sectionsOf(start, surface);
  if (part === "panel") {
    return withSections(start, surface, movedPanel(sections, index, spanwiseMm, chordwiseMm));
  }
  const section = sections[index]!;
  const range = (field: SectionField) => sectionFieldRange(sections, index, field);
  const positionMm = moved(section.positionMm, spanwiseMm, range("positionMm"));
  const change =
    part === "leadingEdge"
      ? { positionMm, sweepOffsetMm: moved(section.sweepOffsetMm, chordwiseMm, range("sweepOffsetMm")) }
      : { positionMm, chordMm: moved(section.chordMm, chordwiseMm, range("chordMm")) };
  return withSections(start, surface, sections.map((s, i) => (i === index ? { ...s, ...change } : s)));
}

function movedPanel(sections: Section[], outer: number, spanwiseMm: number, chordwiseMm: number): Section[] {
  // The root is fixed, so the innermost panel moves only its outer section.
  const first = Math.max(1, outer - 1);
  const [minPosition] = sectionFieldRange(sections, first, "positionMm");
  const [, maxPosition] = sectionFieldRange(sections, outer, "positionMm");
  // The neighbors of an imported section can be closer than allowed. Staying put is always fine.
  const spanwise = clamp(Math.round(spanwiseMm), [
    Math.min(0, minPosition - sections[first]!.positionMm),
    Math.max(0, maxPosition - sections[outer]!.positionMm),
  ]);
  const chordwise = Math.round(chordwiseMm);
  return sections.map((s, i) =>
    i < first || i > outer
      ? s
      : { ...s, positionMm: s.positionMm + spanwise, sweepOffsetMm: clamp(s.sweepOffsetMm + chordwise, SWEEP_RANGE) },
  );
}

function moved(start: number, by: number, range: Range): number {
  return Math.round(by) === 0 ? start : clamp(Math.round(start + by), range);
}

function clamp(value: number, [min, max]: Range): number {
  return Math.min(max, Math.max(min, value));
}
