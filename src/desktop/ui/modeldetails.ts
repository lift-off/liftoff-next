import { createVariant } from "./backend.ts";
import type { CalculationMode } from "./backend.ts";
import { VariantHistory } from "./document.ts";
import type { ModelDocument, VariantDraft } from "./document.ts";
import { ask, element } from "./dom.ts";
import type { Variant } from "./model.ts";
import type { Texts } from "./texts.ts";

interface Row {
  /** A new variant has none until the user confirms. */
  history: VariantHistory | undefined;
  /** Where a new variant takes its values from. */
  source: Variant | undefined;
  name: HTMLInputElement;
  description: HTMLTextAreaElement;
}

export interface ModelDetails {
  description: string;
  calculationMode: CalculationMode | null;
  drafts: VariantDraft[];
}

/** Lets the user describe the model, choose its calculation mode and arrange its variants. `undefined` means canceled. */
export async function askModelDetails(doc: ModelDocument, defaultMode: CalculationMode, t: Texts): Promise<ModelDetails | undefined> {
  const texts = t.modelDetails;
  const button = (textContent: string, action: () => void) => {
    const node = element("button", { type: "button", textContent });
    node.addEventListener("click", action);
    return node;
  };
  const field = (label: string, input: HTMLElement) => element("label", {}, label, input);
  const newRow = (history: VariantHistory | undefined, source: Variant | undefined, name: string, description: string): Row => ({
    history,
    source,
    name: element("input", { type: "text", value: name }),
    description: element("textarea", { value: description, rows: 2 }),
  });

  const modelDescription = element("textarea", { value: doc.description, rows: 3 });
  const modes: [CalculationMode | "", string][] = [
    ["", texts.modeAsInSettings(t.calculationModes[defaultMode])],
    ["modern", t.calculationModes.modern],
    ["classic", t.calculationModes.classic],
  ];
  const mode = element("select", {}, ...modes.map(([value, textContent]) => element("option", { value, textContent })));
  mode.value = doc.calculationMode ?? "";
  const list = element("div", { className: "variant-list" });
  let rows = doc.histories.map((history, i) =>
    newRow(history, undefined, history.variant.name || `${t.variant} ${i + 1}`, history.variant.description ?? ""),
  );

  const freeName = (wanted: string) => {
    const names = new Set(rows.map(({ name }) => name.value.trim()));
    let name = wanted;
    for (let n = 2; names.has(name); n++) name = `${wanted} ${n}`;
    return name;
  };
  const add = (source: Variant | undefined, wantedName: string, after = rows.length - 1) => {
    const row = newRow(undefined, source, freeName(wantedName), "");
    rows = rows.toSpliced(after + 1, 0, row);
    show();
    row.name.select();
  };
  const remove = async (row: Row) => {
    if (row.history && (await ask(texts.askDelete(row.name.value), [t.cancel, texts.delete])) !== 1) return;
    rows = rows.filter((other) => other !== row);
    show();
  };
  const show = () => {
    list.replaceChildren(
      ...rows.map((row, i) => {
        const copy = button(texts.copy, () => add(row.history?.variant ?? row.source, texts.copyOf(row.name.value), i));
        const deletion = button(texts.delete, () => void remove(row));
        deletion.disabled = rows.length === 1;
        return element(
          "fieldset",
          {},
          field(texts.name, row.name),
          field(texts.description, row.description),
          element("div", { className: "buttons" }, copy, deletion),
        );
      }),
    );
  };
  show();

  const form = element("form", { method: "dialog" });
  const confirm = element("button", { type: "submit", value: "ok", textContent: t.ok, className: "primary" });
  const dialog = element("dialog", { className: "model-details", ariaLabel: texts.title }, form);
  form.append(
    element("h2", { textContent: texts.title }),
    field(texts.modelDescription, modelDescription),
    field(texts.calculationMode, mode),
    element("small", { textContent: texts.modeNote }),
    element("h2", { textContent: texts.variants }),
    list,
    button(texts.newVariant, () => add(undefined, texts.newVariantName)),
    element("div", { className: "buttons" }, button(t.cancel, () => dialog.close()), confirm),
  );
  document.body.append(dialog);
  dialog.showModal();
  await new Promise((resolve) => dialog.addEventListener("close", resolve, { once: true }));
  dialog.remove();
  if (dialog.returnValue !== "ok") return undefined;

  const drafts = rows.map(async ({ history, source, name, description }) => ({
    history: history ?? new VariantHistory(await createVariant(name.value.trim(), source)),
    name: name.value,
    description: description.value,
  }));
  const calculationMode = (mode.value || null) as CalculationMode | null;
  return { description: modelDescription.value, calculationMode, drafts: await Promise.all(drafts) };
}
