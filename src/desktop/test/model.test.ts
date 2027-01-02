import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import type { OpenModel } from "../ui/backend.ts";
import { polarChart } from "../ui/charts.ts";
import { ModelDocument, VariantHistory, replaceAirfoil } from "../ui/document.ts";
import { planScale, scalePlan } from "../ui/figures.ts";
import {
  aspectRatio,
  dragged,
  isRoughWing,
  sectionFieldRange,
  withAirfoil,
  withAspectRatio,
  withGeneralField,
  withMassWithoutWing,
  withSectionField,
  withSuggestedTail,
  withSuggestions,
  withTailKind,
  withToggledBreak,
  withWingAirfoil,
  withWingspan,
  withoutPanelBreak,
} from "../ui/model.ts";
import type { Variant } from "../ui/model.ts";
import { FROM_ABOVE, FROM_THE_SIDE, drawModel, solidOf } from "../ui/solid.ts";
import { parseNumber, texts } from "../ui/texts.ts";
import { NO_ZOOM, panned, zoomedAt } from "../ui/zoom.ts";
import { fit, hitTest, insertButtonAt, insertButtons, toPx } from "../ui/viewport.ts";

const section = (positionMm: number, chordMm: number, sweepOffsetMm: number) => ({ positionMm, chordMm, sweepOffsetMm });

const variant = {
  id: "1",
  name: "Test",
  wing: { sections: [section(0, 250, 0), section(904, 230, 20), section(1650, 160, 90)] },
  horizontalTail: { distanceFromWingMm: 920, sections: [section(0, 140, 0), section(280, 120, 20)] },
  design: { wingLoadingGPerDm2: 39, liftCoefficient: 0.5 },
} satisfies Variant;

const openModel = (...variants: Variant[]): OpenModel => ({
  id: 1,
  name: "Test",
  variants,
  missingAirfoils: ["MH 32"],
  isSaved: true,
  notes: [],
});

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
  assert.equal(moved.horizontalTail?.distanceFromWingMm, 950);
  assert.deepEqual(moved.horizontalTail?.sections, variant.horizontalTail.sections);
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
  const doc = new VariantHistory(variant);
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
  const doc = new VariantHistory(variant);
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

test("a model without tail can be drawn and dragged", () => {
  const { horizontalTail, ...tailless } = variant;
  const view = fit(tailless, { width: 900, height: 600 });
  assert.deepEqual(hitTest(tailless, view, toPx(view, 904, 20)), { part: "leadingEdge", surface: "wing", index: 1 });
  assert.equal(insertButtons(tailless, view).every((b) => b.surface === "wing"), true);
});

test("only a new shape turns derived sweep offsets into entered ones", () => {
  const sections = variant.wing.sections.map((s) => ({ ...s, isSweepOffsetDerived: true }));
  const imported: Variant = { ...variant, wing: { sections } };
  const marks = (v: Variant) => v.wing.sections.map((s) => s.isSweepOffsetDerived);
  const tip = { surface: "wing", index: 2 } as const;
  assert.deepEqual(marks(withAirfoil(imported, 2, "JX")), [true, true, true]);
  assert.deepEqual(marks(withSectionField(imported, tip, "sparWidthMm", 5)), [true, true, true]);
  assert.deepEqual(marks(withSectionField(imported, tip, "chordMm", 150)), [undefined, undefined, undefined]);
  assert.equal(dragged(imported, { part: "panel", ...tip }, 0.3, 0), imported);
});

test("dragging sections that are too close keeps them in place", () => {
  const sections = [section(0, 250, 0), section(3001, 200, 0), section(3000, 100, 0)];
  const moved = dragged({ ...variant, wing: { sections } }, { part: "panel", surface: "wing", index: 1 }, 0, 5);
  assert.deepEqual(moved.wing.sections[1], section(3001, 200, 5));
});

test("a model is unsaved until the changes are saved or undone", () => {
  const doc = new ModelDocument(openModel(variant), "file");
  assert.equal(doc.isUnsaved, false);
  doc.history.change(withSectionField(variant, { surface: "wing", index: 1 }, "chordMm", 200));
  assert.equal(doc.isUnsaved, true);
  doc.history.undo();
  assert.equal(doc.isUnsaved, false);
  doc.history.redo();
  const sent = doc.variants;
  doc.history.change(variant);
  doc.markSaved(openModel(...sent), sent);
  assert.equal(doc.isUnsaved, true);
  doc.history.undo();
  assert.equal(doc.isUnsaved, false);
});

test("an imported model is unsaved from the start", () => {
  const doc = new ModelDocument(openModel(variant), "imported");
  assert.equal(doc.isUnsaved, true);
  doc.markSaved(openModel(variant), doc.variants);
  assert.equal(doc.isUnsaved, false);
});

test("a missing airfoil is replaced in all variants, and each can undo it", () => {
  const missing = withAirfoil(variant, 0, "MH 32");
  const doc = new ModelDocument(openModel(missing, { ...missing, name: "Other" }), "file");
  replaceAirfoil(doc, "MH 32", "MH32 (8.71%)");
  assert.deepEqual(doc.variants.map(({ wing }) => wing.sections[0]!.airfoil), ["MH32 (8.71%)", "MH32 (8.71%)"]);
  assert.deepEqual(doc.missingAirfoils, []);
  doc.histories[1]!.undo();
  assert.deepEqual(doc.missingAirfoils, ["MH 32"]);
});

test("a missing airfoil counts only while a section uses it", () => {
  const doc = new ModelDocument(openModel(withAirfoil(variant, 0, "MH 32")), "file");
  assert.deepEqual(doc.missingAirfoils, ["MH 32"]);
  doc.history.change(withAirfoil(doc.history.variant, 0, "JX"));
  assert.deepEqual(doc.missingAirfoils, []);
});

test("the drag axis grows for an airfoil with much drag", () => {
  const chart = (drag: number) =>
    polarChart({ selected: [[0.5, drag], [0.8, drag * 1.2]], others: [], compared: undefined, axes: { lift: "", drag: "" }, format: (value) => value.toFixed(2) });
  assert.match(chart(0.02), />0\.05</);
  assert.doesNotMatch(chart(0.02), />0\.10</);
  assert.match(chart(0.06), />0\.10</);
});

test("the plan takes the largest usual scale that fits and keeps it", () => {
  const section = (positionMm: number) => ({ positionMm, chordMm: 200, sweepOffsetMm: 0 });
  const variant: Variant = { id: "a", name: "", wing: { sections: [section(0), section(1650)] }, design: {} };
  assert.equal(planScale(variant, 186, 150), 10);
  const plan = scalePlan(variant, 10, 186, texts.de, String);
  assert.match(plan, /width="186mm" .*viewBox="0 0 186 /);
  assert.match(plan, /M11 14L176 14L176 34L11 34Z/);
});

const pathPoints = (svg: string) =>
  [...svg.matchAll(/[ML](-?[\d.]+) (-?[\d.]+)/g)].map(([, x, y]) => [Number(x), Number(y)] as const);

test("the shaded model lies exactly under the plan", () => {
  const points = pathPoints(drawModel(solidOf(variant), FROM_ABOVE, { x: 100, y: 50, pxPerMm: 0.5 }));
  const right = points.filter(([x]) => x === 100 + 1650 / 2).map(([, y]) => y);
  assert.deepEqual([Math.min(...right), Math.max(...right)], [50 + 90 / 2, 50 + (90 + 160) / 2]);
  assert.equal(Math.min(...points.map(([x]) => x)), 100 - 1650 / 2);
});

test("the turned model always fits into its frame", () => {
  const { horizontalTail, ...withoutTail } = variant;
  for (const solid of [solidOf(variant), solidOf(withoutTail)]) {
    for (let turn = 0; turn < 6; turn += 0.7) {
      for (const tilt of [-0.3, 0.5, Math.PI / 2]) {
        for (const [x, y] of pathPoints(drawModel(solid, { ...FROM_THE_SIDE, turn, tilt }, { width: 720, height: 186, margin: 4 }))) {
          assert.ok(x >= 3.9 && x <= 716.1 && y >= 3.9 && y <= 182.1, `${x} ${y}`);
        }
      }
    }
  }
});

test("zooming keeps the point under the pointer and never shows an empty border", () => {
  const size = { width: 800, height: 400 };
  const at = { x: 600, y: 100 };
  const zoomed = zoomedAt(NO_ZOOM, 2, at, size);
  assert.deepEqual(zoomed, { scale: 2, x: -600, y: -100 });
  assert.deepEqual(panned(zoomed, 5000, -5000, size), { scale: 2, x: 0, y: -400 });
  assert.deepEqual(zoomedAt(zoomed, 0.1, { x: 0, y: 0 }, size), NO_ZOOM);
});

/** Without entered sweep offsets. */
const rough: Variant = {
  id: "2",
  name: "",
  wing: { sections: [section(0, 200, 0), section(1000, 120, 20)].map((s, i) => (i === 0 ? s : { ...s, isSweepOffsetDerived: true })) },
  design: { massWithoutWingG: 900, liftCoefficient: 0.5 },
};
const suggestions = {
  wingLoadingGPerDm2: 40,
  staticMarginPercent: 9,
  horizontalTail: { distanceFromWingMm: 800, sections: [section(0, 100, 0), section(250, 100, 0)] },
};

test("a new wingspan keeps the shape, a new aspect ratio keeps the wingspan", () => {
  const larger = withWingspan(rough, 3000);
  assert.deepEqual(larger.wing.sections.map((s) => [s.positionMm, s.chordMm, s.sweepOffsetMm]), [[0, 300, 0], [1500, 180, 30]]);
  assert.equal(aspectRatio(larger), aspectRatio(rough));
  const slender = withAspectRatio(rough, 2 * aspectRatio(rough));
  assert.deepEqual(slender.wing.sections.map((s) => [s.positionMm, s.chordMm, s.sweepOffsetMm]), [[0, 100, 0], [1000, 60, 10]]);
  assert.ok(isRoughWing(larger) && isRoughWing(slender));
  const swept = withWingspan(variant, 1650);
  assert.deepEqual(swept.wing.sections[2], section(825, 80, 45));
});

test("the rough design adds and removes one break", () => {
  const broken = withToggledBreak(rough);
  assert.deepEqual(broken.wing.sections[1], { ...section(560, 155, 11.25), isSweepOffsetDerived: true });
  assert.ok(isRoughWing(broken));
  assert.deepEqual(withToggledBreak(broken), rough);
});

test("one airfoil for the whole wing replaces those of the breaks", () => {
  const { sections } = withWingAirfoil(withAirfoil(variant, 1, "B"), "A", 9.5).wing;
  assert.deepEqual(sections.map((s) => [s.airfoil, s.thicknessPercent]), [["A", 9.5], [undefined, undefined], ["A", 9.5]]);
});

test("the airfoil of one section brings its thickness", () => {
  const shape = (v: Variant) => v.wing.sections.map((s) => [s.airfoil, s.thicknessPercent]);
  const before = shape(variant);
  const chosen = withAirfoil(variant, 1, "B", 7.6);
  assert.deepEqual(shape(chosen), [before[0], ["B", 7.6], before[2]]);
  assert.deepEqual(shape(withAirfoil(chosen, 1, "C"))[1], ["C", 7.6]);
  assert.deepEqual(shape(withAirfoil(chosen, 1, undefined))[1], [undefined, undefined]);
});

test("suggestions fill gaps and give way to decisions", () => {
  const filled = withSuggestions(rough, suggestions);
  assert.equal(filled.design.wingLoadingGPerDm2, 40);
  assert.equal(filled.horizontalTail?.distanceFromWingMm, 800);
  const next = { ...suggestions, wingLoadingGPerDm2: 50, staticMarginPercent: 11 };
  assert.equal(withSuggestions(filled, next).design.wingLoadingGPerDm2, 50);

  let decided = withGeneralField(filled, "wingLoadingGPerDm2", 45);
  assert.equal(decided.design.massWithoutWingG, undefined);
  decided = withGeneralField(decided, "staticMarginPercent", 12);
  decided = withSectionField(decided, { surface: "horizontalTail", index: 1 }, "chordMm", 80);
  assert.deepEqual(withSuggestions(decided, next), decided);
  assert.equal(withSuggestions(withMassWithoutWing(decided, 1000), next).design.wingLoadingGPerDm2, 50);
});

test("variants can be renamed, added and deleted", () => {
  const second = { ...variant, id: "2", name: "Second" };
  const doc = new ModelDocument(openModel(variant, second), "file");
  const [first, other] = doc.histories;
  const draft = (history: VariantHistory, name: string, description = "") => ({ history, name, description });
  doc.rearrange("", [draft(first!, "Test"), draft(other!, "Second")]);
  assert.ok(!doc.isUnsaved);

  const added = new VariantHistory({ ...variant, id: "3", name: "New" });
  doc.rearrange(" Slope ", [draft(first!, "Renamed", "Thin airfoil"), draft(added, "New")]);
  assert.deepEqual(doc.variants.map(({ name, description }) => [name, description]), [["Renamed", "Thin airfoil"], ["New", undefined]]);
  assert.deepEqual([doc.history, doc.description, doc.isUnsaved], [added, "Slope", true]);

  doc.markSaved(openModel(...doc.variants), doc.variants);
  assert.ok(!doc.isUnsaved);
  doc.rearrange("Slope", [draft(first!, "Renamed", "Thin airfoil")]);
  assert.ok(doc.isUnsaved && doc.history === first);
});

test("a new suggestion is no unsaved change and no undo step", () => {
  const doc = new ModelDocument(openModel(rough), "file");
  doc.settle(doc.history, suggestions);
  assert.equal(doc.history.variant.design.wingLoadingGPerDm2, 40);
  assert.ok(!doc.isUnsaved && !doc.history.canUndo);

  doc.history.change(withMassWithoutWing(doc.history.variant, 2000));
  doc.settle(doc.history, { ...suggestions, wingLoadingGPerDm2: 60 });
  assert.ok(doc.isUnsaved);
  doc.history.undo();
  assert.ok(!doc.isUnsaved);
  assert.equal(doc.history.variant.design.wingLoadingGPerDm2, 40);
});

test("the menu gets exactly the labels that it needs", () => {
  const source = readFileSync(new URL("../src-tauri/src/menu.rs", import.meta.url), "utf8");
  const struct = /pub struct Labels \{(.*?)\n\}/s.exec(source)![1]!;
  const wanted = [...struct.matchAll(/(\w+): String/g)].map(([, name]) => name!.replace(/_(.)/g, (_, c: string) => c.toUpperCase()));
  for (const { menu } of Object.values(texts)) assert.deepEqual(Object.keys(menu).sort(), wanted.toSorted());
});

test("a new name has to be saved, an empty one is ignored", () => {
  const doc = new ModelDocument(openModel(variant), "file");
  const { name } = doc;
  doc.rename("  ");
  assert.equal(doc.name, name);
  assert.equal(doc.isUnsaved, false);
  doc.rename(" Thermikschreck ");
  assert.equal(doc.name, "Thermikschreck");
  assert.equal(doc.savedName, name);
  assert.equal(doc.isUnsaved, true);
});

test("switching to a V-tail keeps the size, and switching back leaves no trace", () => {
  const vTail = withTailKind(variant, "v");
  assert.equal(vTail.vTailOpeningAngleDegrees, 105);
  assert.deepEqual(vTail.horizontalTail, variant.horizontalTail);
  const opened = withGeneralField(vTail, "vTailOpeningAngleDegrees", 120);
  assert.equal(opened.vTailOpeningAngleDegrees, 120);
  assert.equal(withTailKind(opened, "v"), opened);
  assert.deepEqual(withTailKind(opened, "horizontal"), variant);
});

test("a suggested V-tail still follows the other values", () => {
  const tail = { distanceFromWingMm: 800, sections: [section(0, 100, 0), section(250, 100, 0)] };
  const suggested = withSuggestions(withTailKind(withSuggestedTail(variant), "v"), { horizontalTail: tail });
  const opened = withGeneralField(suggested, "vTailOpeningAngleDegrees", 100);
  assert.equal(opened.horizontalTail?.isSuggested, true);
  assert.equal(withTailKind(opened, "horizontal").horizontalTail?.isSuggested, true);
});

test("a V-tail rises and replaces the vertical tail", () => {
  const [flat, raised] = [variant, withTailKind(variant, "v")].map((v) => solidOf(v).parts);
  assert.equal(raised!.length, flat!.length - 1);
  const corners = raised![4]!.flatMap((face) => face.corners);
  const angle = (37.5 * Math.PI) / 180;
  assert.ok(Math.abs(Math.max(...corners.map(([right]) => right)) - 280 * Math.cos(angle)) < 10);
  assert.ok(Math.max(...corners.map(([, , up]) => up)) > 280 * Math.sin(angle));
});
