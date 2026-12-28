import assert from "node:assert/strict";
import { test } from "node:test";
import type { DesignResult, Flight, TestFlightSettings, Verdict } from "../ui/backend.ts";
import { CRASHES, crashScene, nextCrash } from "../ui/crashes.ts";
import type { Crash } from "../ui/crashes.ts";
import { VariantHistory } from "../ui/document.ts";
import { withoutAdoptedBalance } from "../ui/model.ts";
import type { Variant } from "../ui/model.ts";
import { texts } from "../ui/texts.ts";
import { adviceOf, firstTrial, trialRanges, withTrial } from "../ui/trial.ts";

const variant: Variant = {
  id: "1",
  name: "Test",
  wing: { sections: [{ positionMm: 0, chordMm: 250 }, { positionMm: 1650, chordMm: 160 }] },
  design: { wingLoadingGPerDm2: 39, liftCoefficient: 0.5 },
};

const result = {
  overview: { massG: 2827.4, areaDm2: 72.5, aspectRatio: 15 },
  stability: { centersOfGravityMm: { safe: 88.52, glide: 93.1, speed: 97.4 }, neutralPointMm: 125, meanAerodynamicChordMm: 223 },
} as DesignResult;

const trial: TestFlightSettings = { centerOfGravityMm: 88.5, decalageDegrees: 3.4, massG: 2827, start: "glide" };
const format = (value: number, decimals = 1, minDecimals = 0) =>
  value.toLocaleString("en", { maximumFractionDigits: decimals, minimumFractionDigits: minDecimals });

const flight = (verdict: Verdict, decalageDegrees = 3.4, staticMarginPercent = 16): Flight => ({
  verdict, decalageDegrees, staticMarginPercent, isCrash: false, points: [],
});

test("the test flight starts with the chosen level and leaves the decalage to the backend", () => {
  assert.deepEqual(firstTrial(variant, result, "safe", "glide"), { centerOfGravityMm: 88.5, massG: 2827, start: "glide" });
  assert.equal(firstTrial(variant, {}, "safe", "glide"), undefined);
});

test("the test flight starts with the adopted values if there are some", () => {
  const adopted = withTrial(variant, { ...trial, centerOfGravityMm: 91, decalageDegrees: 3 }, result);
  assert.deepEqual(firstTrial(adopted, result, "speed", "noseDown"), { centerOfGravityMm: 91, decalageDegrees: 3, massG: 2827, start: "noseDown" });
});

test("adopting is one undo step and nothing is left to adopt afterwards", () => {
  const history = new VariantHistory(variant);
  const adopted = withTrial(variant, { ...trial, massG: 3000 }, result);
  history.change(adopted);
  assert.deepEqual(history.variant.design, { wingLoadingGPerDm2: 41.379, liftCoefficient: 0.5, centerOfGravityMm: 88.5, decalageDegrees: 3.4 });
  const heavier = { ...result, overview: { ...result.overview!, massG: 41.379 * 72.5 } };
  assert.equal(withTrial(adopted, { ...trial, massG: 3000 }, heavier), adopted);
  history.undo();
  assert.deepEqual(history.variant, variant);
});

test("the same weight leaves the wing loading alone", () => {
  assert.equal(withTrial(variant, trial, result).design.wingLoadingGPerDm2, 39);
});

test("adopted values can be removed", () => {
  assert.deepEqual(withoutAdoptedBalance(withTrial(variant, trial, result)), variant);
});

test("the sliders always reach the present values", () => {
  const ranges = trialRanges({ ...trial, centerOfGravityMm: 200, decalageDegrees: -9, massG: 90000 }, result);
  assert.equal(ranges.centerOfGravityMm[1], 200);
  assert.equal(ranges.decalageDegrees[0], -9);
  assert.equal(ranges.massG[1], 90000);
});

for (const [language, t] of Object.entries(texts)) {
  const { advice } = t.testFlight;
  const adviceFor = (present: Flight, fittingDegrees?: number) =>
    adviceOf(t, format, { flight: present, ...(fittingDegrees === undefined ? {} : { fitting: { decalageDegrees: fittingDegrees, points: [] } }) });

  test(`each verdict says what happens and what helps (${language})`, () => {
    assert.deepEqual(adviceFor(flight("calm"), 3.4), [advice.calm]);
    assert.deepEqual(adviceFor(flight("divesIn", 0), 3.4), [advice.divesIn, advice.useFitting("3.4°")]);
    assert.deepEqual(adviceFor(flight("stalls"), 3.4), [advice.stalls, advice.lessLift]);
    assert.deepEqual(adviceFor(flight("unstable", 3, -2)), [advice.unstable, advice.moveForward]);
    assert.deepEqual(adviceFor(flight("calm", 1.7, 8), 1.7), [advice.calm, advice.lowMargin]);
  });
}

test("both languages have a text for every verdict", () => {
  for (const { testFlight } of Object.values(texts)) {
    const verdicts = Object.values(testFlight.verdicts);
    assert.equal(new Set(verdicts).size, 9);
    assert.ok(verdicts.every((text) => text !== ""));
  }
});

test("every crash animation comes once before one repeats, and never twice in a row", () => {
  assert.equal(CRASHES.length, 14);
  for (const random of [() => 0, () => 0.999999, Math.random]) {
    const seen: Crash[] = [];
    for (let i = 0; i < 40 * CRASHES.length; i++) seen.push(nextCrash(seen, random));
    for (let i = 0; i < seen.length; i += CRASHES.length) assert.equal(new Set(seen.slice(i, i + CRASHES.length)).size, CRASHES.length);
    assert.ok(seen.every((crash, i) => crash !== seen[i - 1]));
  }
});

test("the chance decides which crash animation comes", () => {
  assert.equal(new Set([0, 0.3, 0.6, 0.9].map((value) => nextCrash([], () => value))).size, 4);
});

test("every crash shows a scene of its own", () => {
  const labels = { kit: "Kit", glue: "Glue" };
  const right = { glider: "<path/>", side: 1, labels, startX: -200, distance: "47.3 m" } as const;
  for (const place of [right, { ...right, side: -1 }, { ...right, startX: 0 }] as const) {
    const scenes = CRASHES.map((crash) => crashScene(crash, place));
    assert.equal(new Set(scenes).size, CRASHES.length);
    assert.ok(scenes.every((scene) => !/undefined|NaN/.test(scene)));
  }
});

test("the tape shows the distance that was flown", () => {
  const scene = crashScene("tape", { glider: "", side: 1, labels: { kit: "", glue: "" }, startX: -200, distance: "47.3 m" });
  assert.match(scene, />47\.3 m</);
});
