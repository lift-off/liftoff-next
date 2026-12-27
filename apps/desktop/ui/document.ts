import type { Note, OpenModel } from "./backend.ts";
import { sectionsOf, withReplacedAirfoil, withSuggestions } from "./model.ts";
import type { Selection, Suggestions, Variant } from "./model.ts";

const MAX_UNDO_STEPS = 200;

/** `imported`, `new` and `sample` have no file yet. */
export type Origin = "file" | "imported" | "new" | "sample";

/** An open model. Each variant has its own undo history. */
export class ModelDocument {
  /** The shown variant. */
  history: VariantHistory;
  readonly histories: VariantHistory[];
  notes: Note[];
  #model: OpenModel;
  #name: string;
  #savedName: string;
  #origin: Origin;
  #saved: Variant[];

  constructor(model: OpenModel, origin: Origin) {
    this.#model = model;
    this.#name = this.#savedName = model.name;
    this.#origin = origin;
    this.#saved = model.variants;
    this.notes = model.notes;
    this.histories = model.variants.map((variant) => new VariantHistory(variant));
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
    return this.#name !== this.#savedName || this.variants.some((variant, i) => variant !== this.#saved[i]);
  }

  get isUnsaved(): boolean {
    return this.#origin === "imported" || this.#origin === "new" || this.isEdited;
  }

  /** Suggestions are no change by the user, so they need no undo and no saving. */
  settle(history: VariantHistory, suggestions: Suggestions): void {
    const index = this.histories.indexOf(history);
    const isSaved = this.#saved[index] === history.variant;
    history.settle(suggestions);
    if (isSaved) this.#saved = this.#saved.with(index, history.variant);
  }

  /** `variants` are the ones that were sent. The user may have changed more since. */
  markSaved(model: OpenModel, variants: Variant[]): void {
    this.#model = model;
    this.#name = this.#savedName = model.name;
    this.#origin = "file";
    this.#saved = variants;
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
