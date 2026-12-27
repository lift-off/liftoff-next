import type { RecentModel } from "./backend.ts";
import type { ModelDocument } from "./document.ts";
import { element } from "./dom.ts";
import { helpButton } from "./help.ts";
import { FROM_THE_SIDE, drawModel, solidOf } from "./solid.ts";
import type { Texts } from "./texts.ts";

const PICTURE = { width: 240, height: 130, margin: 10 };

export interface ModelsPageEvents {
  show(doc: ModelDocument): void;
  create(): void;
  open(): void;
  openRecent(model: RecentModel): void;
  importOld(): void;
}

export interface ModelsPageState {
  documents: ModelDocument[];
  recent: RecentModel[];
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

/** Lets the user choose the model to work on. */
export class ModelsPage {
  readonly #root: HTMLElement;
  readonly #events: ModelsPageEvents;

  constructor(root: HTMLElement, events: ModelsPageEvents) {
    this.#root = root;
    this.#events = events;
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  open(): void {
    this.#root.hidden = false;
  }

  close(): void {
    this.#root.hidden = true;
  }

  update({ documents, recent, t, format }: ModelsPageState): void {
    const button = (textContent: string, action: () => void) => {
      const node = element("button", { type: "button", textContent });
      node.addEventListener("click", action);
      return node;
    };
    const open = button(t.open, () => this.#events.open());
    const create = button(t.newModel, () => this.#events.create());
    create.classList.add("primary");
    const start = button("", () => this.#events.create());
    start.className = "start-card";
    start.append(
      element("i", { textContent: "+", ariaHidden: "true" }),
      element("span", {}, element("b", { textContent: t.newModel }), element("small", { textContent: t.newModelHint })),
    );
    const title = element("h1", { textContent: t.models });
    const toolbar = element(
      "header",
      { className: "toolbar" },
      title,
      element("span", { className: "spacer" }),
      button(t.import, () => this.#events.importOld()),
      open,
      create,
      helpButton(t, "first-steps"),
    );
    for (const node of [toolbar, title]) node.dataset["tauriDragRegion"] = "";

    const card = (doc: ModelDocument) => {
      const { wing } = doc.history.variant;
      const facts = [`${t.reports.labels.wingspan} ${format((2 * wing.sections.at(-1)!.positionMm) / 1000, 2, 2)} m`];
      if (doc.histories.length > 1) facts.push(t.variantCount(doc.histories.length));
      const node = button("", () => this.#events.show(doc));
      const { width, height } = PICTURE;
      node.innerHTML = `<svg viewBox="0 0 ${width} ${height}" aria-hidden="true">${drawModel(solidOf(doc.history.variant), FROM_THE_SIDE, PICTURE)}</svg>`;
      node.append(element("b", { textContent: doc.name }), element("small", { textContent: facts.join(", ") }));
      if (doc.isUnsaved) node.append(element("small", { className: "unsaved-note", textContent: t.unsaved }));
      return node;
    };
    const row = (model: RecentModel) => {
      const node = button("", () => this.#events.openRecent(model));
      node.title = model.path;
      node.append(element("b", { textContent: model.name }), element("small", { textContent: model.folder }));
      return node;
    };
    const cards = (docs: ModelDocument[]) => element("div", { className: "model-cards" }, ...docs.map(card));
    const own = documents.filter(({ origin }) => origin !== "sample");
    const samples = documents.filter(({ origin }) => origin === "sample");
    this.#root.replaceChildren(
      toolbar,
      element(
        "main",
        { className: "models-page" },
        start,
        ...(own.length > 0 ? [element("h2", { textContent: t.openModels }), cards(own)] : []),
        ...(recent.length > 0
          ? [element("h2", { textContent: t.recentModels }), element("div", { className: "recent-models" }, ...recent.map(row))]
          : []),
        element("h2", { textContent: t.samples }),
        cards(samples),
        element("p", { textContent: t.aboutSamples }),
      ),
    );
  }
}
