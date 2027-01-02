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
  /** Not in the file. The backend suggested this tail, so it follows the other inputs. */
  isSuggested?: boolean;
}

export interface DesignInputs {
  wingLoadingGPerDm2?: number;
  /** Everything but the wing. The wing loading then is a suggestion. */
  massWithoutWingG?: number;
  staticMarginPercent?: number;
  liftCoefficient?: number;
  /** Without one, the backend suggests a value. */
  tailArmMm?: number;
  /** Adopted from the test flight. The three levels stay suggestions. */
  centerOfGravityMm?: number;
  decalageDegrees?: number;
  /** The marks are not in the file. */
  isWingLoadingSuggested?: boolean;
  isStaticMarginSuggested?: boolean;
}

/** For the inputs that the user has not decided. */
export interface Suggestions {
  wingLoadingGPerDm2?: number;
  staticMarginPercent?: number;
  horizontalTail?: HorizontalTail;
}

/** Imported variants may lack inputs. */
export interface Variant {
  id: string;
  name: string;
  description?: string;
  wing: { sections: Section[] };
  /** Real size along the halves if it is a V-tail. */
  horizontalTail?: HorizontalTail;
  /** Between the two halves, seen from behind. Only a V-tail has one. */
  vTailOpeningAngleDegrees?: number;
  design: DesignInputs;
  neutralPoint?: { minLiftCoefficient?: number; maxLiftCoefficient?: number };
  spar?: { construction?: SparConstruction; maxLiftCoefficient?: number; maxSpeedMPerS?: number };
  wingJoiner?: { shape?: JoinerShape };
  sparBuild?: SparBuild;
}

/** What the user has already built of a carbon spar. The lengths are in the order of laying. */
export interface SparBuild {
  confirmedCuts: RovingCut[];
  leftUpperLaidMm?: number[];
  leftLowerLaidMm?: number[];
  rightUpperLaidMm?: number[];
  rightLowerLaidMm?: number[];
}

/** Rovings with the same length in one spar cap, from the center line. */
export interface RovingCut {
  lengthMm: number;
  count: number;
}

export type WingSparCap = "leftUpper" | "leftLower" | "rightUpper" | "rightLower";

export type SparConstruction = "carbon" | "pine";
export type JoinerShape = "round" | "rectangular";

/** What the window shows about the open variant. */
export type View = "design" | "form" | "centerOfGravity" | "performance" | "testFlight" | "spar" | "wingJoiner";

export const VIEWS: View[] = ["design", "form", "centerOfGravity", "performance", "testFlight", "spar", "wingJoiner"];

export function isStrengthView(view: View): boolean {
  return view === "spar" || view === "wingJoiner";
}

export type Surface = "wing" | "horizontalTail";
export type TailKind = "horizontal" | "v";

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

export type GeneralField =
  | "distanceFromWingMm"
  | "vTailOpeningAngleDegrees"
  | "wingLoadingGPerDm2"
  | "staticMarginPercent"
  | "liftCoefficient"
  | "lowestLiftCoefficient"
  | "highestLiftCoefficient"
  | "sparLiftCoefficient"
  | "sparSpeedMPerS";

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
/** Of the half span, for a break that Liftoff inserts. */
const USUAL_BREAK_POSITION = 0.56;
const MAX_POSITION_MM = 5000;
const CHORD_RANGE: Range = [10, 1000];
const SWEEP_RANGE: Range = [-1000, 1000];
const TAIL_DISTANCE_RANGE: Range = [0, 5000];
const USUAL_OPENING_ANGLE = 105;

interface Input {
  /** Without one, the value belongs to the variant itself. */
  group?: "horizontalTail" | "design" | "neutralPoint" | "spar";
  key: string;
  range: Range;
  /** What the core uses if nothing is entered. */
  usual?: number;
}

const INPUTS: Record<GeneralField, Input> = {
  distanceFromWingMm: { group: "horizontalTail", key: "distanceFromWingMm", range: TAIL_DISTANCE_RANGE },
  vTailOpeningAngleDegrees: { key: "vTailOpeningAngleDegrees", range: [60, 170] },
  wingLoadingGPerDm2: { group: "design", key: "wingLoadingGPerDm2", range: [1, 300] },
  staticMarginPercent: { group: "design", key: "staticMarginPercent", range: [1, 30] },
  liftCoefficient: { group: "design", key: "liftCoefficient", range: [0.1, 1.2] },
  lowestLiftCoefficient: { group: "neutralPoint", key: "minLiftCoefficient", range: [0.1, 1.2], usual: 0.5 },
  highestLiftCoefficient: { group: "neutralPoint", key: "maxLiftCoefficient", range: [0.1, 1.2], usual: 0.8 },
  sparLiftCoefficient: { group: "spar", key: "maxLiftCoefficient", range: [0.1, 2], usual: 1 },
  sparSpeedMPerS: { group: "spar", key: "maxSpeedMPerS", range: [1, 150], usual: 40 },
};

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

export function generalFieldRange(variant: Variant, field: GeneralField): Range {
  const [min, max] = INPUTS[field].range;
  if (field === "lowestLiftCoefficient") return [min, generalField(variant, "highestLiftCoefficient") ?? max];
  if (field === "highestLiftCoefficient") return [generalField(variant, "lowestLiftCoefficient") ?? min, max];
  return [min, max];
}

export function generalField(variant: Variant, field: GeneralField): number | undefined {
  const { group, key, usual } = INPUTS[field];
  const values = group === undefined ? variant : variant[group];
  return (values as Record<string, number | undefined> | undefined)?.[key] ?? usual;
}

export function withGeneralField(variant: Variant, field: GeneralField, value: number): Variant {
  const { group, key } = INPUTS[field];
  if (group === undefined) return { ...variant, [key]: value };
  if (group === "horizontalTail" && !variant.horizontalTail) return variant;
  if (group === "horizontalTail") variant = withDecidedTail(variant);
  if (field === "wingLoadingGPerDm2") {
    const { massWithoutWingG, isWingLoadingSuggested, ...design } = variant.design;
    variant = { ...variant, design };
  }
  if (field === "staticMarginPercent") {
    const { isStaticMarginSuggested, ...design } = variant.design;
    variant = { ...variant, design };
  }
  return { ...variant, [group]: { ...variant[group], [key]: value } };
}

/** The user changed the tail, so from now on it stays as it is. */
function withDecidedTail(variant: Variant): Variant {
  if (!variant.horizontalTail) return variant;
  const { isSuggested, ...horizontalTail } = variant.horizontalTail;
  return { ...variant, horizontalTail };
}

/** Replaces older suggestions, but nothing that the user decided. */
export function withSuggestions(variant: Variant, suggestions: Suggestions): Variant {
  const { wingLoadingGPerDm2, staticMarginPercent, horizontalTail } = suggestions;
  const design = { ...variant.design };
  if (wingLoadingGPerDm2 !== undefined && (design.wingLoadingGPerDm2 === undefined || design.isWingLoadingSuggested)) {
    Object.assign(design, { wingLoadingGPerDm2, isWingLoadingSuggested: true });
  }
  if (staticMarginPercent !== undefined && (design.staticMarginPercent === undefined || design.isStaticMarginSuggested)) {
    Object.assign(design, { staticMarginPercent, isStaticMarginSuggested: true });
  }
  if (horizontalTail === undefined || (variant.horizontalTail && !hasSuggestedTail(variant))) return { ...variant, design };
  return { ...variant, design, horizontalTail: { ...horizontalTail, isSuggested: true } };
}

export function hasSuggestedTail(variant: Variant): boolean {
  return variant.horizontalTail?.isSuggested === true;
}

export function tailKind(variant: Variant): TailKind {
  return variant.vTailOpeningAngleDegrees === undefined ? "horizontal" : "v";
}

/** Keeps the size of a tail that the user decided. */
export function withTailKind(variant: Variant, kind: TailKind): Variant {
  if (kind === tailKind(variant)) return variant;
  if (kind === "v") return { ...variant, vTailOpeningAngleDegrees: USUAL_OPENING_ANGLE };
  const { vTailOpeningAngleDegrees, ...rest } = variant;
  return rest;
}

export function withSuggestedTail(variant: Variant): Variant {
  const { horizontalTail, ...rest } = variant;
  return rest;
}

export function withMassWithoutWing(variant: Variant, massWithoutWingG: number): Variant {
  return { ...variant, design: { ...variant.design, massWithoutWingG, isWingLoadingSuggested: true } };
}

export function withAdoptedBalance(variant: Variant, centerOfGravityMm: number, decalageDegrees: number): Variant {
  return { ...variant, design: { ...variant.design, centerOfGravityMm, decalageDegrees } };
}

export function withoutAdoptedBalance(variant: Variant): Variant {
  const { centerOfGravityMm, decalageDegrees, ...design } = variant.design;
  return { ...variant, design };
}

export function withSuggestedStaticMargin(variant: Variant): Variant {
  return { ...variant, design: { ...variant.design, isStaticMarginSuggested: true } };
}

export function withTailArm(variant: Variant, tailArmMm: number): Variant {
  return { ...variant, design: { ...variant.design, tailArmMm } };
}

export function withSuggestedTailArm(variant: Variant): Variant {
  const { tailArmMm, ...design } = variant.design;
  return { ...variant, design };
}

export function wingspanMm({ wing }: Variant): number {
  return 2 * wing.sections.at(-1)!.positionMm;
}

export function aspectRatio(variant: Variant): number {
  const { sections } = variant.wing;
  const areaMm2 = sections.slice(1).reduce((sum, outer, i) => {
    const inner = sections[i]!;
    return sum + (outer.positionMm - inner.positionMm) * (outer.chordMm + inner.chordMm);
  }, 0);
  return wingspanMm(variant) ** 2 / areaMm2;
}

/** Nobody has entered a sweep yet. */
export function isRoughWing({ wing }: Variant): boolean {
  return wing.sections.slice(1).every((s) => s.isSweepOffsetDerived);
}

/** Without entered sweep offsets, the quarter-chord line stays straight. */
function withRoughSections(variant: Variant, sections: Section[]): Variant {
  if (!isRoughWing(variant)) return withSections(variant, "wing", sections);
  const rootChordMm = sections[0]!.chordMm;
  const straight = sections.map((s, i) => (i === 0 ? s : { ...s, sweepOffsetMm: (rootChordMm - s.chordMm) / 4 }));
  return withSectionList(variant, "wing", straight);
}

export function withRoughSection(variant: Variant, index: number, change: Partial<Section>): Variant {
  return withRoughSections(variant, variant.wing.sections.map((s, i) => (i === index ? { ...s, ...change } : s)));
}

/** The whole wing grows or shrinks and keeps its shape. */
export function withWingspan(variant: Variant, value: number): Variant {
  const factor = value / wingspanMm(variant);
  const last = variant.wing.sections.length - 1;
  const sections = variant.wing.sections.map((s, i) => ({
    ...s,
    positionMm: i === last ? value / 2 : Math.round(s.positionMm * factor),
    chordMm: Math.round(s.chordMm * factor),
    sweepOffsetMm: Math.round(s.sweepOffsetMm * factor),
  }));
  return withRoughSections(variant, sections);
}

/** Only the chords change, and with them the sweep. */
export function withAspectRatio(variant: Variant, value: number): Variant {
  const factor = aspectRatio(variant) / value;
  const sections = variant.wing.sections.map((s) => ({
    ...s,
    chordMm: Math.round(s.chordMm * factor),
    sweepOffsetMm: Math.round(s.sweepOffsetMm * factor),
  }));
  return withRoughSections(variant, sections);
}

/** Between a wing without a break and one with a single break. */
export function withToggledBreak(variant: Variant): Variant {
  const { sections } = variant.wing;
  const [root, tip] = [sections[0]!, sections.at(-1)!];
  if (sections.length > 2) return withRoughSections(variant, [root, tip]);
  const between = (from: number, to: number) => Math.round(from + (to - from) * USUAL_BREAK_POSITION);
  const panelBreak: Section = {
    positionMm: between(root.positionMm, tip.positionMm),
    chordMm: between(root.chordMm, tip.chordMm),
    sweepOffsetMm: between(root.sweepOffsetMm, tip.sweepOffsetMm),
    ...(isRoughWing(variant) ? { isSweepOffsetDerived: true } : {}),
  };
  return withRoughSections(variant, [root, panelBreak, tip]);
}

export function sparConstruction(variant: Variant): SparConstruction {
  return variant.spar?.construction ?? "carbon";
}

export function withSparConstruction(variant: Variant, construction: SparConstruction): Variant {
  return { ...variant, spar: { ...variant.spar, construction } };
}

export function joinerShape(variant: Variant): JoinerShape {
  return variant.wingJoiner?.shape ?? "round";
}

export function withJoinerShape(variant: Variant, shape: JoinerShape): Variant {
  return { ...variant, wingJoiner: { ...variant.wingJoiner, shape } };
}

/** Usual loads, as in the old Liftoff. */
export const LOAD_CASES: Record<SparConstruction, { name: LoadCase; liftCoefficient: number; speedMPerS: number }[]> = {
  carbon: [
    { name: "allround", liftCoefficient: 0.8, speedMPerS: 30 },
    { name: "large", liftCoefficient: 0.8, speedMPerS: 40 },
    { name: "competition", liftCoefficient: 0.8, speedMPerS: 50 },
    { name: "extreme", liftCoefficient: 0.8, speedMPerS: 60 },
  ],
  pine: [
    { name: "thermal", liftCoefficient: 0.8, speedMPerS: 15 },
    { name: "allround", liftCoefficient: 0.8, speedMPerS: 20 },
    { name: "large", liftCoefficient: 0.8, speedMPerS: 30 },
  ],
};

export type LoadCase = "thermal" | "allround" | "large" | "competition" | "extreme";

/** The value along the half span. Sections without one are skipped. `undefined` if no section has one. */
export function valueAt(sections: Section[], positionMm: number, value: (s: Section) => number | undefined): number | undefined {
  let inner: [number, number] | undefined;
  for (const s of sections) {
    const own = value(s);
    if (own === undefined) continue;
    if (s.positionMm >= positionMm) {
      if (!inner || s.positionMm === inner[0]) return own;
      return inner[1] + ((own - inner[1]) * (positionMm - inner[0])) / (s.positionMm - inner[0]);
    }
    inner = [s.positionMm, own];
  }
  return inner?.[1];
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
  if (surface === "horizontalTail") variant = withDecidedTail(variant);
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

/** Builds the section as thick as its airfoil. `undefined` blends airfoil and thickness between the neighbors. */
export function withAirfoil(variant: Variant, index: number, airfoil: string | undefined, thicknessPercent?: number): Variant {
  const sections = variant.wing.sections.map((section, i) => {
    if (i !== index) return section;
    return airfoil === undefined ? blended(section) : withSectionAirfoil(section, airfoil, thicknessPercent);
  });
  return withSectionList(variant, "wing", sections);
}

/** Uses one airfoil for the whole wing, built as thick as it is. */
export function withWingAirfoil(variant: Variant, airfoil: string, thicknessPercent: number | undefined): Variant {
  const { sections } = variant.wing;
  const changed = sections.map((section, i) =>
    isPanelBreak(sections, i) ? blended(section) : withSectionAirfoil(section, airfoil, thicknessPercent),
  );
  return withSectionList(variant, "wing", changed);
}

function blended({ airfoil, thicknessPercent, ...rest }: Section): Section {
  return rest;
}

/** Keeps the thickness if the one of the airfoil is unknown. */
function withSectionAirfoil(section: Section, airfoil: string, thicknessPercent: number | undefined): Section {
  return { ...section, airfoil, ...(thicknessPercent === undefined ? {} : { thicknessPercent }) };
}

/** An empty description leaves no trace in the file. */
export function withDetails(variant: Variant, name: string, description: string): Variant {
  const { description: _, ...rest } = variant;
  return { ...rest, name, ...(description === "" ? {} : { description }) };
}

export function withReplacedAirfoil(variant: Variant, from: string, to: string): Variant {
  const sections = variant.wing.sections.map((section) => (section.airfoil === from ? { ...section, airfoil: to } : section));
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

export function laidMm(variant: Variant, cap: WingSparCap): number[] {
  return variant.sparBuild?.[`${cap}LaidMm`] ?? [];
}

function withLaidMm(variant: Variant, cap: WingSparCap, lengths: number[]): Variant {
  const { [`${cap}LaidMm` as const]: _, ...others } = variant.sparBuild ?? { confirmedCuts: [] };
  const build = { ...others, ...(lengths.length > 0 ? { [`${cap}LaidMm`]: lengths } : {}) };
  return { ...variant, sparBuild: build };
}

/** The first roving confirms the cuts that the user sees. */
export function withLaidRoving(variant: Variant, cuts: RovingCut[], cap: WingSparCap, lengthMm: number): Variant {
  const started = variant.sparBuild ? variant : withConfirmedCuts(variant, cuts);
  return withLaidMm(started, cap, [...laidMm(variant, cap), lengthMm]);
}

export function withoutRoving(variant: Variant, cap: WingSparCap, lengthMm: number): Variant {
  const laid = laidMm(variant, cap);
  const index = laid.lastIndexOf(lengthMm);
  return index < 0 ? variant : withLaidMm(variant, cap, laid.toSpliced(index, 1));
}

export function withoutLastRoving(variant: Variant, cap: WingSparCap): Variant {
  const last = laidMm(variant, cap).at(-1);
  return last === undefined ? variant : withoutRoving(variant, cap, last);
}

export function withConfirmedCuts(variant: Variant, confirmedCuts: RovingCut[]): Variant {
  return { ...variant, sparBuild: { ...variant.sparBuild, confirmedCuts } };
}

/** Whether the variants differ in nothing but the laid rovings. */
export function isSameDesign(a: Variant, b: Variant): boolean {
  const design = ({ sparBuild: _, ...rest }: Variant) => JSON.stringify(rest);
  return design(a) === design(b);
}
