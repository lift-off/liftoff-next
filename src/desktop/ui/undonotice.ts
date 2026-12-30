import { element } from "./dom.ts";
import type { Texts } from "./texts.ts";

const SHOWN_MS = 20_000;

/** Tells for a while what was deleted and offers to bring it back. Covers no dialog. */
export class UndoNotice {
  readonly #root = element("div", { className: "undo-notice", role: "status", hidden: true });
  readonly #undo: () => void;
  #timer = 0;

  constructor(undo: () => void) {
    this.#undo = undo;
    document.body.append(this.#root);
    this.#root.addEventListener("pointerenter", () => clearTimeout(this.#timer));
    this.#root.addEventListener("pointerleave", () => this.#startTimer());
  }

  show(name: string, t: Texts): void {
    const undo = element("button", { type: "button", className: "link", textContent: t.undoDelete });
    undo.addEventListener("click", () => {
      this.hide();
      this.#undo();
    });
    const close = element("button", { type: "button", className: "icon", textContent: "×", title: t.closeNotice, ariaLabel: t.closeNotice });
    close.addEventListener("click", () => this.hide());
    this.#root.replaceChildren(element("span", { textContent: t.deleted(name) }), undo, close);
    this.#root.hidden = false;
    this.#startTimer();
  }

  hide(): void {
    clearTimeout(this.#timer);
    this.#root.hidden = true;
  }

  #startTimer(): void {
    clearTimeout(this.#timer);
    this.#timer = window.setTimeout(() => this.hide(), SHOWN_MS);
  }
}
