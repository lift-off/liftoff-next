import type { DesignResult, Flight, StartMode, TestFlightResult, TestFlightSettings } from "./backend.ts";
import { withAdoptedBalance, withGeneralField } from "./model.ts";
import type { Range, StabilityLevel, Variant } from "./model.ts";
import type { Texts } from "./texts.ts";

type Format = (value: number, decimals?: number, minDecimals?: number) => string;

/** Below this static margin, a first flight needs more. */
const LOW_MARGIN_PERCENT = 10;
/** Nobody can build it more exactly. */
const SAME_DECALAGE_DEGREES = 0.15;

/** What the test flight starts with: the adopted values, otherwise the chosen level with the fitting decalage. */
export function firstTrial(variant: Variant, { stability, overview }: DesignResult, level: StabilityLevel, start: StartMode): TestFlightSettings | undefined {
  if (!stability || overview?.massG === undefined) return undefined;
  const { centerOfGravityMm, decalageDegrees } = variant.design;
  return {
    centerOfGravityMm: centerOfGravityMm ?? roundTo(stability.centersOfGravityMm[level], 1),
    ...(decalageDegrees === undefined ? {} : { decalageDegrees }),
    massG: roundTo(overview.massG, 0),
    start,
  };
}

/** The variant with the values of the trial. The same variant if nothing differs. */
export function withTrial(variant: Variant, trial: TestFlightSettings, { overview }: DesignResult): Variant {
  const { centerOfGravityMm, decalageDegrees, massG } = trial;
  if (decalageDegrees === undefined || overview?.massG === undefined) return variant;
  const isSameMass = roundTo(overview.massG, 0) === massG;
  const isSameBalance = variant.design.centerOfGravityMm === centerOfGravityMm && variant.design.decalageDegrees === decalageDegrees;
  if (isSameMass && isSameBalance) return variant;
  const balanced = withAdoptedBalance(variant, centerOfGravityMm, decalageDegrees);
  return isSameMass ? balanced : withGeneralField(balanced, "wingLoadingGPerDm2", roundTo(massG / overview.areaDm2, 3));
}

export interface TrialRanges {
  centerOfGravityMm: Range;
  decalageDegrees: Range;
  massG: Range;
}

/** What the sliders cover. They always reach the present values. */
export function trialRanges({ centerOfGravityMm, decalageDegrees, massG }: TestFlightSettings, { stability, overview }: DesignResult): TrialRanges {
  const chordMm = stability?.meanAerodynamicChordMm ?? 0;
  const neutralPointMm = stability?.neutralPointMm ?? centerOfGravityMm;
  const modelMassG = overview?.massG ?? massG;
  const reach = (min: number, max: number, value: number): Range => [Math.min(Math.floor(min), value), Math.max(Math.ceil(max), value)];
  return {
    centerOfGravityMm: reach(neutralPointMm - 0.5 * chordMm, neutralPointMm + 0.15 * chordMm, centerOfGravityMm),
    decalageDegrees: reach(-3, 9, decalageDegrees ?? 0),
    massG: reach(modelMassG * 0.5, modelMassG * 2, massG),
  };
}

/** What the flight means and what helps. */
export function adviceOf(t: Texts, format: Format, { flight, fitting }: TestFlightResult & { flight: Flight }): string[] {
  const { verdict, staticMarginPercent, decalageDegrees } = flight;
  const { advice } = t.testFlight;
  const lines = [advice[verdict]];
  const isFitting = fitting !== undefined && Math.abs(fitting.decalageDegrees - decalageDegrees) < SAME_DECALAGE_DEGREES;
  const mustMoveForward = verdict === "unstable" || verdict === "barelyStable";
  if (mustMoveForward) lines.push(advice.moveForward);
  else if (verdict !== "calm" && verdict !== "recovers") {
    if (fitting && !isFitting) lines.push(advice.useFitting(`${format(fitting.decalageDegrees, 1, 1)}°`));
    else if (verdict === "stalls") lines.push(advice.lessLift);
    else lines.push(advice.moveForward);
  }
  if (!mustMoveForward && staticMarginPercent < LOW_MARGIN_PERCENT) lines.push(advice.lowMargin);
  return lines;
}

export function roundTo(value: number, decimals: number): number {
  return Number(value.toFixed(decimals));
}
