import assert from "node:assert/strict";
import { test } from "node:test";
import type { CapBuild, RovingBuild } from "../ui/backend.ts";
import { isSameDesign, laidMm, withConfirmedCuts, withLaidRoving, withoutLastRoving, withoutRoving } from "../ui/model.ts";
import type { Variant } from "../ui/model.ts";
import { missingRovings } from "../ui/sparbuild.ts";

const variant: Variant = { id: "1", name: "Test", wing: { sections: [] }, design: {} };
const cuts = [
  { lengthMm: 900, count: 1 },
  { lengthMm: 500, count: 2 },
];

test("the first roving confirms the cuts, later ones do not", () => {
  const started = withLaidRoving(variant, cuts, "leftUpper", 900);
  assert.deepEqual(started.sparBuild, { confirmedCuts: cuts, leftUpperLaidMm: [900] });
  const other = withLaidRoving(started, [], "rightLower", 500);
  assert.deepEqual(other.sparBuild!.confirmedCuts, cuts);
  assert.deepEqual(withConfirmedCuts(other, []).sparBuild, { ...other.sparBuild, confirmedCuts: [] });
});

test("a laid roving can be taken back", () => {
  const laid = [900, 500, 500].reduce((v, length) => withLaidRoving(v, cuts, "leftUpper", length), variant);
  assert.deepEqual(laidMm(withoutRoving(laid, "leftUpper", 900), "leftUpper"), [500, 500]);
  assert.deepEqual(laidMm(withoutLastRoving(laid, "leftUpper"), "leftUpper"), [900, 500]);
  assert.equal(withoutLastRoving(laid, "leftLower"), laid);
  assert.ok(isSameDesign(laid, variant));
  assert.ok(!isSameDesign(laid, { ...laid, name: "Other" }));
});

test("quick taps never lay more than the cap needs", () => {
  const cap: CapBuild = { cap: "leftUpper", laidMm: [[], [500]], laidCount: 1, unusedMm: [], laidAtStations: [] };
  const build: RovingBuild = { cuts, countPerCap: 3, caps: [cap], isChanged: false };
  const once = withLaidRoving(variant, cuts, "leftUpper", 500);
  assert.equal(missingRovings(build, cap, 1, once), 1);
  assert.equal(missingRovings(build, cap, 1, withLaidRoving(once, cuts, "leftUpper", 500)), 0);
  assert.equal(missingRovings(build, cap, 0, withLaidRoving(once, cuts, "leftUpper", 500)), 1);
});
