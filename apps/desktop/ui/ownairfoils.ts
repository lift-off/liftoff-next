import type { AirfoilPage } from "./airfoils.ts";
import { deleteAirfoil, importAirfoils, loadAirfoil, newAirfoil } from "./backend.ts";
import type { Airfoil, FileProblem } from "./backend.ts";
import { editAirfoil } from "./airfoileditor.ts";
import type { AirfoilEditorState } from "./airfoileditor.ts";
import { ask } from "./dom.ts";
import type { Texts } from "./texts.ts";

const MAX_LISTED_NAMES = 8;

/** The app around the airfoil page. */
export interface AirfoilOwner {
  /** The model whose airfoils the page shows. Without one, only the library changes. */
  model(): number | undefined;
  look(): Pick<AirfoilEditorState, "t" | "format">;
  /** The open models that use the airfoil. */
  usersOf(airfoil: string): number[];
  /** After a change of the library. */
  changed(isInModel: boolean): Promise<void>;
  /** `undoDelete` can bring it back. */
  deleted(airfoil: string): void;
}

/** Creates, changes, imports and deletes the airfoils of the user. */
export class OwnAirfoils {
  readonly #page: AirfoilPage;
  readonly #owner: AirfoilOwner;

  constructor(page: AirfoilPage, owner: AirfoilOwner) {
    this.#page = page;
    this.#owner = owner;
  }

  async create(): Promise<void> {
    await this.#edit("", true, await newAirfoil());
  }

  /** Changes the airfoil, or a copy of it. */
  async edit(name: string, isCopy: boolean): Promise<void> {
    const airfoil = await loadAirfoil(this.#owner.model(), name);
    if (airfoil) await this.#edit(isCopy ? this.#owner.look().t.modelDetails.copyOf(name) : name, isCopy, airfoil);
  }

  async #edit(name: string, isNew: boolean, airfoil: Airfoil): Promise<void> {
    const saved = await editAirfoil({ documentId: this.#owner.model(), name, isNew, airfoil, ...this.#owner.look() });
    if (!saved) return;
    await this.#owner.changed(saved.isInModel);
    if (isNew) this.#page.showNew(saved.name);
    else void this.#page.reload();
    // Without polars there is no glide ratio, so Liftoff computes them.
    this.#page.computePolars([saved.name]);
  }

  async delete(name: string): Promise<void> {
    const { t } = this.#owner.look();
    if ((await ask(t.airfoilEditor.askDelete(name), [t.cancel, t.airfoilEditor.delete])) !== 1) return;
    let canUndo: boolean;
    try {
      canUndo = await deleteAirfoil(name, this.#owner.usersOf(name));
    } catch (error) {
      await tellProblem(t, error);
      return;
    }
    await this.#owner.changed(false);
    void this.#page.reload();
    if (canUndo) this.#owner.deleted(name);
  }

  /** The airfoil analysis then computes missing polars. */
  async import(fromFolder: boolean): Promise<void> {
    const { t } = this.#owner.look();
    const report = await importAirfoils(fromFolder).catch((error: unknown) => tellProblem(t, error));
    if (!report) return;
    await this.#owner.changed(false);
    const { imported, alreadyThere, nameTaken, outlineUnclear, failed } = report;
    const shown = imported[0] ?? alreadyThere[0];
    if (shown !== undefined) this.#page.showNew(shown);
    this.#page.computePolars(imported);
    const lines = [
      t.imported(imported.length),
      alreadyThere.length > 0 ? t.alreadyThere(alreadyThere.length) : "",
      nameTaken.length > 0 ? t.nameTaken(shortList(nameTaken, t)) : "",
      outlineUnclear.length > 0 ? t.checkOutlines(shortList(outlineUnclear, t)) : "",
      failed.length > 0 ? t.notImported(shortList(failed, t)) : "",
    ];
    await ask(lines.filter(Boolean).join("\n"), [t.ok]);
  }
}

async function tellProblem(t: Texts, error: unknown): Promise<undefined> {
  await ask(t.fileProblems[error as FileProblem] ?? String(error), [t.ok]);
}

function shortList(names: string[], t: Texts): string {
  const rest = names.length - MAX_LISTED_NAMES;
  return names.slice(0, MAX_LISTED_NAMES).join(", ") + (rest > 0 ? ` ${t.more(rest)}` : "");
}
