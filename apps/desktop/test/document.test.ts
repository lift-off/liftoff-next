import assert from "node:assert/strict";
import { test } from "node:test";
import type { OpenModel } from "../ui/backend.ts";
import { ModelDocument } from "../ui/document.ts";

test("another calculation mode is an unsaved change", () => {
  const variant = { id: "1", name: "", wing: { sections: [] }, design: {} };
  const model = { id: 1, name: "Glider", calculationMode: null, variants: [variant], missingAirfoils: [], isSaved: true, notes: [] } as unknown as OpenModel;
  const doc = new ModelDocument(model, "file");
  assert.equal(doc.isUnsaved, false);
  doc.setCalculationMode("classic");
  assert.equal(doc.isUnsaved, true);
  doc.markSaved(model, doc.variants);
  assert.equal(doc.isUnsaved, false);
  assert.equal(doc.calculationMode, "classic");
});

test("a state from another device replaces the shown one and keeps the variant", () => {
  const variant = (id: string, name: string) => ({ id, name, wing: { sections: [] }, design: {} });
  const model = (name: string) => ({ id: 1, name: "Glider", calculationMode: null, variants: [variant("1", name), variant("2", name)], missingAirfoils: [], isSaved: true, notes: [] }) as unknown as OpenModel;
  const doc = new ModelDocument(model("here"), "file");
  doc.history = doc.histories[1]!;
  doc.takeOver(model("there"));
  assert.equal(doc.history.variant.id, "2");
  assert.equal(doc.history.variant.name, "there");
  assert.equal(doc.isUnsaved, false);
});
