import type { Selection, Variant } from "./model.ts";

const MAX_UNDO_STEPS = 200;

/** An open model with its undo history. */
export class ModelDocument {
  readonly name: string;
  selection: Selection = { surface: "wing", index: 1 };
  #variant: Variant;
  #undo: Variant[] = [];
  #redo: Variant[] = [];
  #session: string | undefined;

  constructor(name: string, variant: Variant) {
    this.name = name;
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
    this.#show(variant);
    if (same(variant, this.#undo.at(-1)!)) {
      this.#undo.pop();
      this.#session = undefined;
    }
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
    this.selection = { surface, index: Math.min(index, variant[surface].sections.length - 1) };
  }
}

function same(a: Variant, b: Variant): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}
