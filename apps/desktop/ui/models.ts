import type { OwnModel } from "./backend.ts";
import type { ModelDocument } from "./document.ts";
import { element, showContextMenu } from "./dom.ts";
import { helpButton } from "./help.ts";
import { withSuggestions } from "./model.ts";
import type { Variant } from "./model.ts";
import { FROM_THE_SIDE, drawModel, solidOf } from "./solid.ts";
import type { Texts } from "./texts.ts";

const PICTURE = { width: 240, height: 130, margin: 10 };

/** What a card stands for: an open model, a file, or both. */
export type ModelTarget = { doc: ModelDocument; file?: OwnModel } | { doc?: undefined; file: OwnModel };

export interface ModelsPageEvents {
  show(doc: ModelDocument): void;
  create(): void;
  openFile(model: OwnModel): void;
  rename(target: ModelTarget): void;
  copy(target: ModelTarget): void;
  delete(target: ModelTarget): void;
}

export interface ModelsPageState {
  documents: ModelDocument[];
  /** `undefined` while Liftoff still reads them. */
  files: OwnModel[] | undefined;
  /** Where the models of the user are. */
  folder: string;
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

  update({ documents, files, folder, t, format }: ModelsPageState): void {
    const button = (textContent: string, action: () => void) => {
      const node = element("button", { type: "button", textContent });
      node.addEventListener("click", action);
      return node;
    };
    const create = button(t.newModel, () => this.#events.create());
    create.classList.add("primary");
    const start = button("", () => this.#events.create());
    start.className = "start-card";
    start.append(
      element("i", { textContent: "+", ariaHidden: "true" }),
      element("span", {}, element("b", { textContent: t.newModel }), element("small", { textContent: t.newModelHint })),
    );
    const card = (name: string, variant: Variant | undefined, variantCount: number, notes: Node[], target: ModelTarget, action: () => void) => {
      const node = button("", action);
      const { width, height } = PICTURE;
      const picture = variant ? drawModel(solidOf(variant), FROM_THE_SIDE, PICTURE) : "";
      node.innerHTML = `<svg viewBox="0 0 ${width} ${height}" aria-hidden="true">${picture}</svg>`;
      node.append(element("b", { textContent: name }));
      if (variant) {
        const facts = [`${t.reports.labels.wingspan} ${format((2 * variant.wing.sections.at(-1)!.positionMm) / 1000, 2, 2)} m`];
        if (variantCount > 1) facts.push(t.variantCount(variantCount));
        node.append(element("small", { textContent: facts.join(", ") }));
      }
      node.append(...notes);

      const isSample = target.doc?.origin === "sample";
      // A damaged file can only be deleted.
      const isReadable = target.doc !== undefined || target.file.preview !== null;
      const items = [
        ...(isReadable && !isSample ? [{ label: t.renameCard, action: () => this.#events.rename(target) }] : []),
        ...(isReadable ? [{ label: t.modelDetails.copy, action: () => this.#events.copy(target) }] : []),
        ...(isSample ? [] : [{ label: t.deleteCard, action: () => this.#events.delete(target) }]),
      ];
      const more = element("button", { type: "button", className: "card-menu", textContent: "…", title: t.cardMenu, ariaLabel: `${t.cardMenu}: ${name}` });
      more.addEventListener("click", () => {
        const { left, bottom } = more.getBoundingClientRect();
        showContextMenu(left, bottom + 4, items);
      });
      const frame = element("div", { className: "model-card" }, node, more);
      frame.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        showContextMenu(e.clientX, e.clientY, items);
      });
      return frame;
    };
    const openCard = (doc: ModelDocument, file?: OwnModel) => {
      const notes = doc.isUnsaved ? [element("small", { className: "unsaved-note", textContent: t.unsaved })] : [];
      return card(doc.name, doc.history.variant, doc.histories.length, [...place(file), ...notes], { doc, file }, () => this.#events.show(doc));
    };
    const place = (file?: OwnModel) => (file?.folder ? [element("small", { textContent: t.inFolder(file.folder) })] : []);
    const fileCard = (file: OwnModel) => {
      const doc = documents.find(({ id }) => id === file.documentId);
      if (doc) return openCard(doc, file);
      const { preview } = file;
      const variant = preview ? withSuggestions(preview.variant, preview.suggestions) : undefined;
      const notes = preview ? [] : [element("small", { className: "problem", textContent: t.unreadable })];
      const node = card(file.name, variant, preview?.variantCount ?? 0, [...place(file), ...notes], { file }, () => this.#events.openFile(file));
      node.title = file.path;
      return node;
    };

    const samples = documents.filter(({ origin }) => origin === "sample");
    const withoutFile = documents.filter(({ id, origin }) => origin !== "sample" && !files?.some(({ documentId }) => documentId === id));
    const own = [...withoutFile.toReversed().map((doc) => openCard(doc)), ...(files ?? []).map(fileCard)];
    const isEmpty = files !== undefined && own.length === 0;
    const title = element("h1", { textContent: t.models });
    const toolbar = element(
      "header",
      { className: "toolbar" },
      title,
      element("span", { className: "spacer" }),
      ...(isEmpty ? [] : [create]),
      helpButton(t, "first-steps"),
    );
    for (const node of [toolbar, title]) node.dataset["tauriDragRegion"] = "";
    this.#root.replaceChildren(
      toolbar,
      element(
        "main",
        { className: "models-page" },
        ...(isEmpty ? [start] : []),
        ...(own.length > 0
          ? [
              element("h2", { textContent: t.myModels }),
              element("p", { textContent: t.savedIn(folder) }),
              element("div", { className: "model-cards" }, ...own),
            ]
          : []),
        element("h2", { textContent: t.samples }),
        element("p", { textContent: t.aboutSamples }),
        element("div", { className: "model-cards" }, ...samples.map((doc) => openCard(doc))),
      ),
    );
  }
}
