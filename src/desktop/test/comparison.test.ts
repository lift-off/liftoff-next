import assert from "node:assert/strict";
import { test } from "node:test";
import { compareVariants } from "../ui/comparison.ts";
import type { Section, Variant } from "../ui/model.ts";
import { texts } from "../ui/texts.ts";

const t = texts.en;
const format = (value: number, decimals = 1, minDecimals = 0) =>
  value.toLocaleString("en", { maximumFractionDigits: decimals, minimumFractionDigits: minDecimals });
const section = (positionMm: number, chordMm: number): Section => ({ positionMm, chordMm, sweepOffsetMm: 0, airfoil: "MH 32" });
const variant = (id: string, ...sections: Section[]): Variant => ({ id, name: id, wing: { sections }, design: { wingLoadingGPerDm2: 50 } });
const rowsOf = (...variants: Variant[]) =>
  compareVariants(variants.map((variant) => ({ variant, result: {} })), t, format).flatMap(({ rows }) => rows);
const find = (rows: ReturnType<typeof rowsOf>, label: string) => rows.find((row) => row.label === label);

test("values that look the same after rounding are identical", () => {
  const rows = rowsOf(variant("a", section(0, 200), section(1000, 120)), variant("b", section(0, 200.001), section(1000, 130)));
  assert.equal(find(rows, `${t.root}: ${t.terms.chordMm[0]}`)?.isDifferent, false);
  assert.deepEqual(find(rows, `${t.tip}: ${t.terms.chordMm[0]}`)?.cells, ["120", "130"]);
  assert.equal(find(rows, `${t.tip}: ${t.terms.chordMm[0]}`)?.isDifferent, true);
});

test("the tip is compared with the tip, also with another number of breaks", () => {
  const rows = rowsOf(variant("a", section(0, 200), section(1000, 120)), variant("b", section(0, 200), section(500, 180), section(1000, 120)));
  assert.equal(find(rows, `${t.tip}: ${t.terms.chordMm[0]}`)?.isDifferent, false);
  assert.deepEqual(find(rows, `${t.panelBreak(1)}: ${t.terms.chordMm[0]}`)?.cells, ["–", "180"]);
});

test("rows without any value are left out", () => {
  const rows = rowsOf(variant("a", section(0, 200), section(1000, 120)), variant("b", section(0, 200), section(1000, 120)));
  assert.equal(find(rows, t.terms.massG[0]!), undefined);
  assert.ok(rows.every(({ isDifferent }) => !isDifferent));
});
