import type { CalculationMode, Note, OpenModel } from "./backend.ts";
import { sectionsOf, withDetails, withReplacedAirfoil, withSuggestions } from "./model.ts";
import type { Selection, Suggestions, Variant } from "./model.ts";

const MAX_UNDO_STEPS = 200;

/** `imported`, `new` and `sample` have no file yet. */
export type Origin = "file" | "imported" | "new" | "sample";

/** A variant as the user wants it. */
export interface VariantDraft {
  history: VariantHistory;
  name: string;
  description: string;
}

/** An open model. Each variant has its own undo history. */
export class ModelDocument {
  /** The shown variant. */
  history: VariantHistory;
  histories: readonly VariantHistory[];
  notes: Note[];
  #model: OpenModel;
  #name: string;
  #savedName: string;
  #origin: Origin;
  #description: string;
  #calculationMode: CalculationMode | null;
  /** The backend changed one of its airfoils since the last save. */
  #isAirfoilChanged = false;
  #saved: { description: string; calculationMode: CalculationMode | null; variants: Map<VariantHistory, Variant> };

  constructor(model: OpenModel, origin: Origin) {
    this.#model = model;
    this.#name = this.#savedName = model.name;
    this.#origin = origin;
    this.notes = model.notes;
    this.histories = model.variants.map((variant) => new VariantHistory(variant));
    this.#description = model.description ?? "";
    this.#calculationMode = model.calculationMode;
    this.#saved = this.#state();
    this.history = this.histories[0]!;
  }

  get id(): number {
    return this.#model.id;
  }

  get name(): string {
    return this.#name;
  }

  get savedName(): string {
    return this.#savedName;
  }

  /** An empty name changes nothing. */
  rename(name: string): void {
    this.#name = name.trim() || this.#name;
  }

  get description(): string {
    return this.#description;
  }

  /** `null` means: as in the settings. */
  get calculationMode(): CalculationMode | null {
    return this.#calculationMode;
  }

  setCalculationMode(mode: CalculationMode | null): void {
    this.#calculationMode = mode;
  }

  get origin(): Origin {
    return this.#origin;
  }

  get variants(): Variant[] {
    return this.histories.map(({ variant }) => variant);
  }

  /** Airfoils that a section still names, but that nobody has. */
  get missingAirfoils(): string[] {
    const used = new Set(this.variants.flatMap(({ wing }) => wing.sections.map((s) => s.airfoil)));
    return this.#model.missingAirfoils.filter((name) => used.has(name));
  }

  get isEdited(): boolean {
    const { description, calculationMode, variants } = this.#saved;
    if (this.#calculationMode !== calculationMode) return true;
    if (this.#name !== this.#savedName || this.#isAirfoilChanged || this.#description !== description || this.histories.length !== variants.size) return true;
    const saved = [...variants];
    return this.histories.some((history, i) => history !== saved[i]![0] || history.variant !== saved[i]![1]);
  }

  get isUnsaved(): boolean {
    return this.#origin === "imported" || this.#origin === "new" || this.isEdited;
  }

  /** Suggestions are no change by the user, so they need no undo and no saving. */
  settle(history: VariantHistory, suggestions: Suggestions): void {
    const { variants } = this.#saved;
    const isSaved = variants.get(history) === history.variant;
    history.settle(suggestions);
    if (isSaved) variants.set(history, history.variant);
  }

  /** `variants` are the ones that were sent. The user may have changed more since. */
  markSaved(model: OpenModel, variants: Variant[]): void {
    this.#model = model;
    this.#name = this.#savedName = model.name;
    this.#origin = "file";
    this.#isAirfoilChanged = false;
    this.#saved = {
      description: this.#description,
      calculationMode: this.#calculationMode,
      variants: new Map(this.histories.map((history, i) => [history, variants[i]!])),
    };
  }

  /** Shows what another device saved. The steps to undo are gone, because they belong to the old state. */
  takeOver(model: OpenModel): void {
    const shown = this.history.variant.id;
    this.#model = model;
    this.#name = this.#savedName = model.name;
    this.#description = model.description ?? "";
    this.#calculationMode = model.calculationMode;
    this.#isAirfoilChanged = false;
    this.histories = model.variants.map((variant) => new VariantHistory(variant));
    this.history = this.histories.find(({ variant }) => variant.id === shown) ?? this.histories[0]!;
    this.#saved = this.#state();
  }

  /** Renames, describes, adds and deletes variants. Shows a new variant, if there is one. */
  rearrange(description: string, drafts: VariantDraft[]): void {
    const before = this.histories;
    const place = before.indexOf(this.history);
    this.#description = description.trim();
    this.histories = drafts.map(({ history }) => history);
    for (const { history, name, description } of drafts) {
      history.change(withDetails(history.variant, name.trim(), description.trim()));
    }
    const added = this.histories.findLast((history) => !before.includes(history));
    if (added) this.history = added;
    else if (!this.histories.includes(this.history)) this.history = this.histories[Math.min(place, this.histories.length - 1)]!;
  }

  #state() {
    return { description: this.#description, calculationMode: this.#calculationMode, variants: new Map(this.histories.map((history) => [history, history.variant])) };
  }

  markAirfoilChanged(): void {
    this.#isAirfoilChanged = true;
  }

  /** Takes over the airfoils that were found. */
  updateAirfoils(model: OpenModel): void {
    this.#model = model;
    this.notes = [...this.notes, ...model.notes];
  }
}

/** Uses another airfoil in all variants. Each variant can undo it. */
export function replaceAirfoil(doc: ModelDocument, from: string, to: string): void {
  for (const history of doc.histories) history.change(withReplacedAirfoil(history.variant, from, to));
}

export class VariantHistory {
  selection: Selection = { surface: "wing", index: 1 };
  #variant: Variant;
  #undo: Variant[] = [];
  #redo: Variant[] = [];
  #session: string | undefined;

  constructor(variant: Variant) {
    this.#variant = variant;
  }

  get variant(): Variant {
    return this.#variant;
  }

  get canUndo(): boolean {
    return this.#undo.length > 0;
  }

  get canRedo(): boolean {
    return this.#redo.length > 0;
  }

  /** Changes with the same `session` become one undo step. */
  change(variant: Variant, session?: string): void {
    if (same(variant, this.#variant)) return;
    if (session === undefined || session !== this.#session) {
      this.#undo.push(this.#variant);
      if (this.#undo.length > MAX_UNDO_STEPS) this.#undo.shift();
    }
    this.#session = session;
    this.#redo = [];
    const before = this.#undo.at(-1)!;
    if (same(variant, before)) {
      this.#undo.pop();
      this.#session = undefined;
      this.#show(before);
    } else {
      this.#show(variant);
    }
  }

  settle(suggestions: Suggestions): void {
    const settled = withSuggestions(this.#variant, suggestions);
    if (!same(settled, this.#variant)) this.#show(settled);
  }

  undo(): void {
    const variant = this.#undo.pop();
    if (!variant) return;
    this.#redo.push(this.#variant);
    this.#session = undefined;
    this.#show(variant);
  }

  redo(): void {
    const variant = this.#redo.pop();
    if (!variant) return;
    this.#undo.push(this.#variant);
    this.#session = undefined;
    this.#show(variant);
  }

  #show(variant: Variant): void {
    this.#variant = variant;
    const { surface, index } = this.selection;
    const count = sectionsOf(variant, surface).length;
    this.selection = count === 0 ? { surface: "wing", index: 1 } : { surface, index: Math.min(index, count - 1) };
  }
}

function same(a: Variant, b: Variant): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}
