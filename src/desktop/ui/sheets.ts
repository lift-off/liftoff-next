import type { CalculationMode, DesignResult, Details, JoinerMaterial, Performance, Problem, Spar, Stability, VTail } from "./backend.ts";
import { lineChart } from "./charts.ts";
import { element } from "./dom.ts";
import { planScale, rootProfile, scalePlan, sparSketch } from "./figures.ts";
import { generalField, joinerShape, sectionsOf, sparConstruction, surfacesOf } from "./model.ts";
import type { StabilityLevel, Surface, Variant } from "./model.ts";
import { ModelView } from "./modelview.ts";
import type { Look } from "./modelview.ts";
import { assumedParts, problemText, sectionName, surfaceName } from "./texts.ts";
import type { Texts } from "./texts.ts";

export type Report = "design" | "polars" | "neutralPoint" | "spar" | "wingJoiner" | "comparison" | "plan";

export const REPORTS: Report[] = ["design", "polars", "neutralPoint", "spar", "wingJoiner", "comparison", "plan"];

export interface ReportInput {
  modelName: string;
  variant: Variant;
  result: DesignResult;
  /** All variants of the model, with their results. */
  variants: { variant: Variant; result: DesignResult }[];
  /** Of the wing root, with the chord 1. */
  rootOutline: [number, number][] | undefined;
  /** How the design report shows the model. */
  look: Look;
  /** Calculated like the old Liftoff. */
  calculationMode: CalculationMode;
  date: string;
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

type Child = Node | string;

/** Inside the margins of an A4 sheet. */
const CONTENT_WIDTH_MM = 186;
const PLAN_HEIGHT_MM = 150;
const MODEL_FRAME = { width: 720, height: 172 };
const SPAR_ROWS = { first: 24, next: 32 };
const LEVELS: StabilityLevel[] = ["safe", "glide", "speed"];
/** Lift coefficients that suit the levels, as in the old Liftoff. */
const LEVEL_LIFTS: Record<StabilityLevel, [number, number]> = { safe: [0.6, 0.7], glide: [0.5, 0.6], speed: [0.4, 0.5] };
const MATERIALS: JoinerMaterial[] = ["carbon", "glass", "steel"];

/** The A4 sheets of a report. */
export function reportSheets(report: Report, input: ReportInput): HTMLElement[] {
  const pages = PAGES[report](input);
  const { modelName, variant, calculationMode, date, t } = input;
  const madeWith = `${t.reports.madeWith} · ${t.modelDetails.calculationMode}: ${t.calculationModes[calculationMode]}`;
  return pages.map((content, i) => {
    const subject = report === "comparison" ? modelName : [modelName, variant.name].filter(Boolean).join(", ");
    const number = pages.length > 1 ? t.reports.page(i + 1, pages.length) : "";
    return element(
      "article",
      { className: "sheet" },
      element("header", {}, element("h2", { textContent: t.reports.names[report] }), element("span", { textContent: subject })),
      ...content,
      element("footer", {}, element("span", { textContent: madeWith }), element("span", { textContent: number }), element("span", { textContent: date })),
    );
  });
}

const PAGES: Record<Report, (input: ReportInput) => Child[][]> = {
  design: (input) => {
    const { overview, details, performance, problem } = input.result;
    if (!overview || !details || !performance) return [failure(input, problem)];
    return [designPage(input, overview, details, performance)];
  },
  polars: (input) => {
    const { performance, problem } = input.result;
    return [performance ? polarsPage(input, performance) : failure(input, problem)];
  },
  neutralPoint: (input) => {
    const { stability, details, problem } = input.result;
    return [stability && details ? neutralPointPage(input, stability, details) : failure(input, problem)];
  },
  spar: (input) => (input.result.spar ? sparPages(input, input.result.spar) : [failure(input, input.result.sparProblem)]),
  wingJoiner: (input) => (input.result.spar ? joinerPages(input, input.result.spar) : [failure(input, input.result.sparProblem)]),
  comparison: (input) => [comparisonPage(input)],
  plan: (input) => [planPage(input)],
};

function designPage(input: ReportInput, overview: NonNullable<DesignResult["overview"]>, d: Details, performance: Performance): Child[] {
  const { t, format, variant, rootOutline } = input;
  const { labels } = t.reports;
  const number = (value: number, decimals: number, unit = "") => `${format(value, decimals, decimals)}${unit && ` ${unit}`}`;
  const airfoil = ({ name, zeroLiftAngleDegrees, zeroLiftMomentCoefficient }: Details["rootAirfoil"]) =>
    `${name} (α₀ ${number(zeroLiftAngleDegrees, 2)}°, cm₀ ${number(zeroLiftMomentCoefficient, 4)})`;
  const { sections } = variant.wing;
  const breaks = sections.slice(1, -1).map((s) => `${format(s.chordMm)} (${format(s.positionMm)})`);
  const wing: Fact[] = [
    [t.terms.massG[0]!, number(overview.massG ?? 0, 0, "g")],
    [t.terms.wingLoadingGPerDm2[0]!, number(variant.design.wingLoadingGPerDm2 ?? 0, 1, "g/dm²")],
    [labels.faiWingLoading, number(d.faiWingLoadingGPerDm2, 1, "g/dm²")],
    [labels.wingspan, `${format(2 * sections.at(-1)!.positionMm)} mm`],
    [labels.rootChord, `${format(sections[0]!.chordMm)} mm`],
    [labels.tipChord, `${format(sections.at(-1)!.chordMm)} mm`],
    [t.terms.areaDm2[0]!, number(overview.areaDm2, 1, "dm²")],
    [t.terms.aspectRatio[0]!, number(overview.aspectRatio, 1)],
    [labels.taper, number(d.effectiveTaperRatio, 2)],
    [labels.meanChord, number(d.meanChordMm, 0, "mm")],
    [labels.areaBisectingChord, number(d.areaBisectingChordMm, 0, "mm")],
    [labels.areaBisectingPosition, number(d.areaBisectingPositionMm, 0, "mm")],
  ];
  const balance: Fact[] = [
    [labels.centerOfGravityAt(number(variant.design.liftCoefficient ?? 0, 1)), number(d.centerOfGravityMm, 0, "mm *")],
    [t.terms.neutralPointMm[0]!, number(d.neutralPointMm, 0, "mm *")],
    [labels.staticMarginDistance, number(d.staticMarginMm, 0, "mm")],
    [t.terms.staticMarginPercent[0]!, number(variant.design.staticMarginPercent ?? 0, 1, "%")],
    [labels.recommendedStaticMargin, number(d.recommendedStaticMarginPercent, 1, "%")],
    [labels.zeroLiftMoment, number(d.zeroLiftMomentCoefficient, 4)],
  ];
  const vTail: Fact[] | undefined = d.vTail && [
    [labels.vTailArm, number(d.tailArmMm, 0, "mm")],
    [t.terms.vTailOpeningAngleDegrees[0]!, `${number(d.vTail.openingAngleDegrees, 0)}°`],
    [labels.vTailArea, `${number(d.tailAreaDm2, 1, "dm²")} (${number(d.tailAreaPercentOfWing, 1, "%")})`],
    [labels.vTailWingspan, number(d.tailWingspanMm, 0, "mm")],
    [labels.meanChord, number(d.tailMeanChordMm, 0, "mm")],
    [t.vTail.horizontalArea, number(d.vTail.horizontalAreaDm2, 1, "dm²")],
    [t.vTail.verticalArea, number(d.vTail.verticalAreaDm2, 1, "dm²")],
    [t.vTail.recommendedVerticalArea, number(d.verticalTailAreaDm2, 1, "dm²")],
    [labels.tailVolume, number(d.horizontalTailVolumeCoefficient, 2)],
    [labels.yawStability, number(d.thiesYawStabilityFactor, 1)],
  ];
  const tail: Fact[] = vTail ?? [
    [labels.tailArmBoth, number(d.tailArmMm, 0, "mm")],
    [labels.tailArea, `${number(d.tailAreaDm2, 1, "dm²")} (${number(d.tailAreaPercentOfWing, 1, "%")})`],
    [labels.tailWingspan, number(d.tailWingspanMm, 0, "mm")],
    [labels.tailMeanChord, number(d.tailMeanChordMm, 0, "mm")],
    [labels.verticalTailArea, number(d.verticalTailAreaDm2, 1, "dm²")],
    [labels.tailVolume, number(d.horizontalTailVolumeCoefficient, 2)],
    [labels.yawStability, number(d.thiesYawStabilityFactor, 1)],
  ];
  const { columns } = t.reports;
  const heads = [
    [t.liftCoefficientShort, ""],
    ["V", "m/s"],
    ["V", "km/h"],
    [columns.reynoldsRoot, columns.thousands],
    [columns.reynoldsMiddle, columns.thousands],
    [columns.reynoldsTip, columns.thousands],
    [columns.profileDrag, "cw"],
    [columns.inducedDrag, "cw"],
    [columns.otherDrag, "cw"],
    [columns.totalDrag, "cw"],
    [t.terms.glideRatio[0]!, ""],
    [columns.sinkRate, "m/s"],
    [t.terms.decalage[0]!, "°"],
    [`${t.centerOfGravityShort} *`, "mm"],
  ].map(([name, unit]) => [name!, unit === "cw" ? t.terms.dragCoefficient[0]! : unit!] as Head);
  const rows = performance.points.map((p) => ({
    isUncertain: p.isUncertain,
    cells: [
      format(p.liftCoefficient, 1, 1),
      format(p.speedMPerS, 1, 1),
      format(p.speedMPerS * 3.6, 1, 1),
      ...[p.reynoldsAtRoot, p.reynolds, p.reynoldsAtTip].map((re) => format(re / 1000, 0)),
      ...[p.profileDragCoefficient, p.inducedDragCoefficient, p.otherDragCoefficient, p.dragCoefficient].map((c) => format(c, 4, 4)),
      format(p.glideRatio, 1, 1),
      format(p.sinkRateMPerS, 2, 2),
      format(p.decalageDegrees, 1, 1),
      format(p.centerOfGravityMm, 0),
    ],
  }));
  const mark = { name: t.centerOfGravityShort, atMm: d.centerOfGravityMm, kind: "strong" as const };
  return [
    modelFigure(input),
    note(assumedParts(t, variant)),
    facts([
      [labels.rootAirfoil, airfoil(d.rootAirfoil)],
      [labels.tipAirfoil, airfoil(d.tipAirfoil)],
      ...(breaks.length > 0 ? ([[labels.breakChords, `${breaks.join(", ")} mm`]] as Fact[]) : []),
    ]),
    element("div", { className: "columns" },
      element("section", {}, element("h3", { textContent: t.surfaces.wing }), facts(wing)),
      element("section", {}, element("h3", { textContent: t.reports.balance }), facts(balance), figure(rootProfile(rootOutline, sections[0]!.chordMm, [mark], format))),
      element("section", {}, element("h3", { textContent: vTail ? t.reports.vTailSuggestion : t.reports.tailSuggestion }), facts(tail)),
    ),
    element("h3", { textContent: t.reports.performance }),
    ...(rows.length > 0 ? [table(heads, rows)] : [problem(t.noPolars)]),
    ...(rows.some((row) => row.isUncertain) ? [note(t.uncertainPoints)] : []),
    note(`* ${t.reports.straightWing}`),
    ...vTailNotes(t, d.vTail),
  ];
}

function surfaceTitle({ variant, t, format }: ReportInput, surface: Surface): string {
  const angle = surface === "horizontalTail" ? variant.vTailOpeningAngleDegrees : undefined;
  const name = surfaceName(t, variant, surface);
  return angle === undefined ? name : `${name}, ${t.terms.vTailOpeningAngleDegrees[0]} ${format(angle)}°`;
}

function vTailNotes(t: Texts, vTail: VTail | undefined): HTMLElement[] {
  if (!vTail) return [];
  return [...(vTail.isTooSteep ? [note(t.vTail.tooSteep)] : []), note(t.vTail.note)];
}

function modelFigure({ variant, look, t }: ReportInput): HTMLElement {
  const { width, height } = MODEL_FRAME;
  const result = figure(`<svg viewBox="0 0 ${width} ${height}" role="application" tabindex="0" aria-label="${look.is3d ? t.model3d : t.plan}"></svg>`, "model");
  new ModelView(result.querySelector("svg")!, look, 4, MODEL_FRAME).update(variant);
  return result;
}

function polarsPage({ t, format }: ReportInput, { points, allroundIndex, thermalIndex, speedIndex }: Performance): Child[] {
  if (points.length === 0) return [problem(t.noPolars)];
  const speeds = points.map((p) => p.speedMPerS);
  const chart = (title: string, value: (p: Performance["points"][number]) => number) =>
    element("section", {}, element("h3", { textContent: title }), figure(lineChart({
      points: points.map((p) => ({ x: p.speedMPerS, y: value(p), isUncertain: p.isUncertain })),
      xRange: [Math.min(...speeds), Math.max(...speeds)],
      selected: undefined,
      label: "",
      format,
    })));
  const { performanceIndex } = t.terms;
  return [
    chart(t.reports.glidePolar, (p) => p.glideRatio),
    chart(t.reports.sinkPolar, (p) => p.sinkRateMPerS),
    ...(points.some((p) => p.isUncertain) ? [note(t.uncertainPoints)] : []),
    element("h3", { textContent: performanceIndex[0]! }),
    facts([
      ["Allround", format(allroundIndex, 2, 2)],
      [t.thermal, format(thermalIndex, 2, 2)],
      ["Speed", format(speedIndex, 2, 2)],
    ]),
    note(performanceIndex[1]!),
  ];
}

function neutralPointPage(input: ReportInput, s: Stability, d: Details): Child[] {
  const { t, format, variant, result, rootOutline } = input;
  const { labels } = t.reports;
  const mm = (value: number) => `${format(value, 0)} mm`;
  const wing: Fact[] = [
    [t.terms.areaDm2[0]!, `${format(result.overview!.areaDm2, 1, 1)} dm²`],
    [t.terms.aspectRatio[0]!, format(result.overview!.aspectRatio, 1, 1)],
    [t.terms.meanAerodynamicChord[0]!, mm(s.meanAerodynamicChordMm)],
    [labels.wingAerodynamicCenter, `${mm(s.wingAerodynamicCenterMm)} *`],
  ];
  const tail: Fact[] = [
    [labels.area, `${format(s.tailAreaDm2, 1, 1)} dm²`],
    [t.terms.aspectRatio[0]!, format(s.tailAspectRatio, 1, 1)],
    [t.terms.meanAerodynamicChord[0]!, mm(s.tailMeanAerodynamicChordMm)],
    [labels.tailAerodynamicCenter, `${mm(s.tailAerodynamicCenterMm)} **`],
    ...(s.vTail
      ? ([
          [t.terms.vTailOpeningAngleDegrees[0]!, `${format(s.vTail.openingAngleDegrees)}°`],
          [t.vTail.horizontalArea, `${format(s.vTail.horizontalAreaDm2, 1, 1)} dm²`],
          [t.vTail.verticalArea, `${format(s.vTail.verticalAreaDm2, 1, 1)} dm²`],
        ] as Fact[])
      : []),
    [labels.tailDistance, mm(variant.horizontalTail!.distanceFromWingMm)],
    [t.terms.tailArm[0]!, mm(s.tailArmMm)],
  ];
  const rows = s.range.map((row) => ({
    cells: [
      format(row.liftCoefficient, 1, 1),
      row.decalageDegrees === undefined ? "–" : `${format(row.decalageDegrees, 1, 1)}°`,
      mm(row.centerOfPressureMm),
      ...LEVELS.map((level) => mm(row.centersOfGravityMm[level])),
    ],
    strong: LEVELS.flatMap((level, i) => {
      const [min, max] = LEVEL_LIFTS[level];
      return row.liftCoefficient > min - 0.01 && row.liftCoefficient < max + 0.01 ? [i + 3] : [];
    }),
  }));
  const heads: Head[] = [
    [t.liftCoefficientShort, ""],
    [t.terms.decalage[0]!, ""],
    [`${t.terms.centerOfPressure[0]!} *`, ""],
    ...LEVELS.map((level): Head => [`${t.levels[level]} *`, ""]),
  ];
  const { centerOfGravityMm: adoptedMm, decalageDegrees: adoptedDecalage } = variant.design;
  const adopted: Fact[] = [
    ...(adoptedMm === undefined ? [] : [[`${t.terms.centerOfGravityMm[0]!}: ${t.adopted.title}`, `${format(adoptedMm, 1)} mm *`] as Fact]),
    ...(adoptedDecalage === undefined ? [] : [[`${t.terms.decalage[0]!}: ${t.adopted.title}`, `${format(adoptedDecalage, 1)}°`] as Fact]),
  ];
  const marks = [
    ...LEVELS.map((level) => ({ name: t.levels[level], atMm: s.centersOfGravityMm[level], kind: "" as const })),
    ...(adoptedMm === undefined ? [] : [{ name: t.adopted.title, atMm: adoptedMm, kind: "strong" as const }]),
    { name: t.neutralPointShort, atMm: s.neutralPointMm, kind: "np" as const },
  ];
  return [
    facts([[labels.rootAirfoil, d.rootAirfoil.name]]),
    ...surfacesOf(variant).flatMap((surface) => [element("h3", { textContent: surfaceTitle(input, surface) }), sectionsTable(input, surface)]),
    element("h3", { textContent: t.reports.results }),
    element("div", { className: "columns" }, facts(wing), facts(tail)),
    facts([
      [t.terms.neutralPointMm[0]!, `${mm(s.neutralPointMm)} *`],
      [`${t.terms.neutralPointMethods[0]!} Althaus, Perseke, Schenk`, [s.althausMm, s.persekeMm, s.schenkMm].map((value) => format(value, 0)).join(", ") + " mm *"],
    ]),
    element("h3", { textContent: t.reports.settings }),
    element("div", { className: "columns wide-first" },
      table(heads, rows),
      figure(rootProfile(rootOutline, variant.wing.sections[0]!.chordMm, marks, format)),
    ),
    note(labels.sketchAt(format(variant.design.liftCoefficient ?? 0, 2, 1))),
    facts(LEVELS.map((level) => [t.levels[level], t.reports.levelUses[level]])),
    ...(adopted.length > 0 ? [facts(adopted)] : []),
    note(`* ${t.reports.behindRoot}  ** ${t.reports.behindTailRoot}`),
    ...vTailNotes(t, s.vTail),
  ];
}

function sparPages(input: ReportInput, { stations, maxLiftN }: Spar): Child[][] {
  const { t, format, variant } = input;
  const { labels, columns } = t.reports;
  const construction = sparConstruction(variant);
  const isCarbon = construction === "carbon";
  const materials = t.reports.sparMaterials[construction];
  const intro = [
    element("div", { className: "columns wide-first" },
      facts([
        [t.terms.rovings[0]!, t.constructions[construction]],
        [labels.capMaterial, materials.cap],
        [labels.webMaterial, materials.web],
        [labels.coreMaterial, materials.core],
        [t.terms.sparLiftCoefficient[0]!, format(generalField(variant, "sparLiftCoefficient")!, 2, 1)],
        [t.terms.sparSpeedMPerS[0]!, `${format(generalField(variant, "sparSpeedMPerS")!, 1)} m/s`],
      ]),
      figure(sparSketch()),
    ),
    note(t.reports.materialWarning),
    note(t.sparNote(format(maxLiftN, 0))),
  ];
  const heads: Head[] = [
    [columns.position, "mm"],
    [columns.sparWidth, "b, mm"],
    [columns.moment, "Nm"],
    [columns.shearForce, "N"],
    [columns.airfoilThickness, "H, mm"],
    [columns.withoutSkin, "h, mm"],
    [columns.sectionModulus, "mm³"],
    [columns.shearArea, "mm²"],
    [columns.web, "h1, mm"],
    [columns.cap, "t, mm"],
    ...(isCarbon ? ([[columns.rovings, ""]] as Head[]) : []),
    [columns.wall, "t1, mm"],
    [columns.core, "N"],
    ...(isCarbon ? ([[columns.tally, ""]] as Head[]) : []),
  ];
  const strong = isCarbon ? [10] : [9];
  const rows = stations.map((s) => ({
    strong,
    cells: [
      format(s.positionMm, 0),
      format(s.sparWidthMm, 1, 1),
      format(s.bendingMomentNm, 1, 1),
      format(s.shearForceN, 1, 1),
      format(s.airfoilThicknessMm, 1, 1),
      format(s.shearWebHeightMm + 2 * s.sparCapHeightMm, 1, 1),
      format(s.sectionModulusMm3, 0),
      format(s.shearAreaMm2, 2, 2),
      format(s.shearWebHeightMm, 1, 1),
      format(s.sparCapHeightMm, 2, 2),
      ...(isCarbon ? [String(s.rovingCount)] : []),
      format(s.shearWebThicknessMm, 2, 2),
      format(s.coreShearCapacityN, 0),
      ...(isCarbon ? [""] : []),
    ],
  }));
  return strengthPages(input, intro, heads, rows, isCarbon ? "tally" : "");
}

function joinerPages(input: ReportInput, { stations }: Spar): Child[][] {
  const { t, format, variant } = input;
  const { labels, columns } = t.reports;
  const shape = joinerShape(variant);
  const isRound = shape === "round";
  const intro = [
    facts([
      [labels.joinerShape, t.joinerShapes[shape]],
      [t.terms.sparLiftCoefficient[0]!, format(generalField(variant, "sparLiftCoefficient")!, 2, 1)],
      [t.terms.sparSpeedMPerS[0]!, `${format(generalField(variant, "sparSpeedMPerS")!, 1)} m/s`],
    ]),
    note(t.reports.joinerQuality),
    note(t.reports.joinerSleeve),
    note(`${isRound ? t.reports.joinerRound : t.reports.joinerRectangular} ${t.reports.joinerDash}`),
  ];
  const heads: Head[] = [
    [columns.position, "mm"],
    [columns.sparWidth, "mm"],
    ...MATERIALS.map((material): Head => [t.joinerMaterials[material], isRound ? "ø mm" : `${columns.width}, mm`]),
    [columns.maxWidth, "mm"],
    [columns.maxHeight, "mm"],
  ];
  const rows = stations.map(({ positionMm, sparWidthMm, wingJoiner }) => ({
    strong: MATERIALS.flatMap((material, i) => (wingJoiner[material].fits ? [i + 2] : [])),
    cells: [
      format(positionMm, 0),
      format(sparWidthMm, 1, 1),
      ...MATERIALS.map((material) => {
        const { sizeMm } = wingJoiner[material];
        return sizeMm === undefined ? "–" : format(sizeMm, 1, 1);
      }),
      format(Math.max(0, wingJoiner.maxWidthMm), 1, 1),
      format(Math.max(0, wingJoiner.maxHeightMm), 1, 1),
    ],
  }));
  return strengthPages(input, intro, heads, rows, "");
}

function comparisonPage({ variants, t, format }: ReportInput): Child[] {
  const heads: Head[] = [
    [t.variant, ""],
    [t.reports.labels.wingspan, "mm"],
    [t.terms.areaDm2[0]!, "dm²"],
    [t.terms.massG[0]!, "g"],
    [t.reports.columns.bestGlide, ""],
    ["Allround", ""],
    [t.thermal, ""],
    ["Speed", ""],
  ];
  const optional = (value: number | undefined, decimals: number) => (value === undefined ? "–" : format(value, decimals, decimals));
  const rows = variants.map(({ variant, result: { overview, performance } }, i) => {
    const index = performance && performance.points.length > 0 ? performance : undefined;
    const best = overview?.bestGlideRatio;
    return {
      cells: [
        variant.name || `${t.variant} ${i + 1}`,
        format(2 * variant.wing.sections.at(-1)!.positionMm),
        optional(overview?.areaDm2, 1),
        optional(overview?.massG, 0),
        (best?.isUncertain ? "≥ " : "") + optional(best?.value, 1),
        optional(index?.allroundIndex, 2),
        optional(index?.thermalIndex, 2),
        optional(index?.speedIndex, 2),
      ],
    };
  });
  const comparison = table(heads, rows);
  comparison.classList.add("named");
  return [comparison, note(t.terms.performanceIndex[1]!), note(t.reports.dash)];
}

function planPage(input: ReportInput): Child[] {
  const { variant, t, format } = input;
  const scale = planScale(variant, CONTENT_WIDTH_MM, PLAN_HEIGHT_MM);
  return [
    element("h3", { textContent: t.reports.scale(format(scale)) }),
    figure(scalePlan(variant, scale, CONTENT_WIDTH_MM, t, format)),
    note(t.reports.scaleHint),
    ...surfacesOf(variant).flatMap((surface) => [element("h3", { textContent: surfaceTitle(input, surface) }), sectionsTable(input, surface)]),
    ...vTailNotes(t, input.result.stability?.vTail),
  ];
}

function sectionsTable({ variant, t, format }: ReportInput, surface: "wing" | "horizontalTail"): HTMLElement {
  const sections = sectionsOf(variant, surface);
  const isWing = surface === "wing";
  const heads: Head[] = [
    [t.section, ""],
    [t.terms.positionMm[0]!, "mm"],
    [t.terms.chordMm[0]!, "mm"],
    [t.terms.sweepOffsetMm[0]!, "mm"],
    ...(isWing ? ([[t.terms.airfoil[0]!, ""]] as Head[]) : []),
  ];
  const rows = sections.map((s, i) => ({
    cells: [
      sectionName(t, sections.length, i),
      format(s.positionMm),
      format(s.chordMm),
      format(s.sweepOffsetMm),
      ...(isWing ? [s.airfoil ?? t.blendedAirfoil] : []),
    ],
  }));
  const node = table(heads, rows);
  node.classList.add("named");
  return node;
}

/** A long table over several sheets, each with the note. The introduction stands on the first one. */
function strengthPages({ t }: ReportInput, intro: Child[], heads: Head[], rows: Row[], className: string): Child[][] {
  const pages: Child[][] = [];
  let at = 0;
  do {
    const count = at === 0 ? SPAR_ROWS.first : SPAR_ROWS.next;
    const part = table(heads, rows.slice(at, at + count));
    if (className) part.classList.add(className);
    const note = element("p", { className: "strength-note", textContent: t.strengthNote });
    pages.push([note, ...(at === 0 ? intro : []), part]);
    at += count;
  } while (at < rows.length);
  return pages;
}

function failure({ t, format }: ReportInput, reason: Problem | undefined): Child[] {
  return [problem(problemText(t, reason ?? { kind: "other" }, format))];
}

type Fact = [name: string, value: string];
type Head = [name: string, unit: string];

interface Row {
  cells: string[];
  /** Columns in bold. */
  strong?: number[];
  isUncertain?: boolean;
}

function facts(list: Fact[]): HTMLElement {
  return element("dl", {}, ...list.flatMap(([name, value]) => [element("dt", { textContent: name }), element("dd", { textContent: value })]));
}

function table(heads: Head[], rows: Row[]): HTMLElement {
  const head = heads.map(([name, unit]) => element("th", { scope: "col" }, name, element("small", { textContent: unit })));
  const body = rows.map(({ cells, strong, isUncertain }) => {
    const row = element("tr", {}, ...cells.map((textContent, i) => element("td", { textContent, className: strong?.includes(i) ? "strong" : "" })));
    row.classList.toggle("uncertain", isUncertain ?? false);
    return row;
  });
  return element("table", {}, element("thead", {}, element("tr", {}, ...head)), element("tbody", {}, ...body));
}

function figure(svg: string, className = ""): HTMLElement {
  const node = element("figure", { className });
  node.innerHTML = svg;
  return node;
}

function note(textContent: string): HTMLElement {
  return element("p", { className: "note", textContent });
}

function problem(textContent: string): HTMLElement {
  return element("p", { className: "problem", textContent });
}
