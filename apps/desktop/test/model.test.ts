import assert from "node:assert/strict";
import { test } from "node:test";
import { ModelDocument } from "../ui/document.ts";
import { dragged, sectionFieldRange, withSectionField, withoutPanelBreak } from "../ui/model.ts";
import type { Variant } from "../ui/model.ts";
import { parseNumber } from "../ui/texts.ts";
import { fit, hitTest, insertButtonAt, insertButtons, toPx } from "../ui/viewport.ts";

const section = (positionMm: number, chordMm: number, sweepOffsetMm: number) => ({ positionMm, chordMm, sweepOffsetMm });

const variant: Variant = {
  wing: { sections: [section(0, 250, 0), section(904, 230, 20), section(1650, 160, 90)] },
  horizontalTail: { distanceFromWingMm: 920, sections: [section(0, 140, 0), section(280, 120, 20)] },
  design: { wingLoadingGPerDm2: 39, liftCoefficient: 0.5 },
};

test("dragging the leading edge moves the section and keeps its chord", () => {
  const { sections } = dragged(variant, { part: "leadingEdge", surface: "wing", index: 1 }, 10.4, -5).wing;
  assert.deepEqual(sections[1], section(914, 230, 15));
  assert.deepEqual([sections[0], sections[2]], [variant.wing.sections[0], variant.wing.sections[2]]);
});

test("dragging the trailing edge changes the chord", () => {
  const { sections } = dragged(variant, { part: "trailingEdge", surface: "wing", index: 0 }, 50, 12).wing;
  assert.deepEqual(sections[0], section(0, 262, 0));
});

test("a section stays between its neighbors", () => {
  const far = dragged(variant, { part: "leadingEdge", surface: "wing", index: 1 }, 5000, 0);
  assert.equal(far.wing.sections[1]!.positionMm, 1645);
  const near = dragged(variant, { part: "leadingEdge", surface: "wing", index: 1 }, -5000, 0);
  assert.equal(near.wing.sections[1]!.positionMm, 5);
});

test("dragging the outer panel keeps its shape", () => {
  const { sections } = dragged(variant, { part: "panel", surface: "wing", index: 2 }, -5000, 7).wing;
  assert.deepEqual(sections, [section(0, 250, 0), section(5, 230, 27), section(751, 160, 97)]);
});

test("dragging the tail changes only its distance", () => {
  const moved = dragged(variant, { part: "panel", surface: "horizontalTail", index: 1 }, 100, 30);
  assert.equal(moved.horizontalTail.distanceFromWingMm, 950);
  assert.deepEqual(moved.horizontalTail.sections, variant.horizontalTail.sections);
});

test("a drag back to the start leaves imported decimals alone", () => {
  const precise = withSectionField(variant, { surface: "wing", index: 1 }, "positionMm", 904.5);
  assert.deepEqual(dragged(precise, { part: "leadingEdge", surface: "wing", index: 1 }, 0.2, 0.2), precise);
});

test("root and tip cannot be deleted", () => {
  assert.equal(withoutPanelBreak(variant, { surface: "wing", index: 0 }), variant);
  assert.equal(withoutPanelBreak(variant, { surface: "wing", index: 2 }), variant);
  assert.equal(withoutPanelBreak(variant, { surface: "wing", index: 1 }).wing.sections.length, 2);
});

test("the tip may move outwards up to the limit", () => {
  assert.deepEqual(sectionFieldRange(variant.wing.sections, 2, "positionMm"), [909, 5000]);
});

test("hit test finds handles, lines and panels", () => {
  const view = fit(variant, { width: 900, height: 600 });
  const at = (x: number, y: number) => hitTest(variant, view, toPx(view, x, y));
  assert.deepEqual(at(904, 20), { part: "leadingEdge", surface: "wing", index: 1 });
  assert.deepEqual(at(904, 250), { part: "trailingEdge", surface: "wing", index: 1 });
  assert.deepEqual(at(904, 135), { part: "leadingEdge", surface: "wing", index: 1 });
  assert.deepEqual(at(450, 130), { part: "panel", surface: "wing", index: 1 });
  assert.deepEqual(at(140, 990), { part: "panel", surface: "horizontalTail", index: 1 });
  assert.equal(at(1200, 700), undefined);
  assert.deepEqual(at(0, 0), { part: "panel", surface: "wing", index: 1 });
});

test("wide panels have a plus button in the middle", () => {
  const view = fit(variant, { width: 900, height: 600 });
  assert.equal(insertButtonAt(variant, view, toPx(view, 452, 130))?.positionMm, 452);
  assert.equal(insertButtonAt(variant, view, toPx(view, 300, 130)), undefined);
});

test("narrow panels have no plus button", () => {
  const narrow = withSectionField(variant, { surface: "wing", index: 1 }, "positionMm", 50);
  const positions = insertButtons(narrow, fit(narrow, { width: 900, height: 600 })).map((b) => b.positionMm);
  assert.deepEqual(positions, [850, 140]);
});

test("one drag is one undo step", () => {
  const doc = new ModelDocument("Test", variant);
  const move = (dx: number) => doc.change(dragged(variant, { part: "leadingEdge", surface: "wing", index: 1 }, dx, 0), "a");
  move(5);
  move(10);
  doc.undo();
  assert.deepEqual(doc.variant, variant);
  assert.equal(doc.canUndo, false);
  doc.redo();
  assert.equal(doc.variant.wing.sections[1]!.positionMm, 914);
});

test("a drag that ends where it began leaves no undo step", () => {
  const doc = new ModelDocument("Test", variant);
  doc.change(dragged(variant, { part: "leadingEdge", surface: "wing", index: 1 }, 5, 0), "a");
  doc.change(variant, "a");
  assert.equal(doc.canUndo, false);
});

test("reads decimal point and comma", () => {
  assert.equal(parseNumber("8,71"), 8.71);
  assert.equal(parseNumber(" 1’250.5 "), 1250.5);
  assert.equal(parseNumber("-12"), -12);
  for (const text of ["", "-", "1e3", "12 mm", "1.2.3"]) assert.equal(parseNumber(text), undefined);
});
