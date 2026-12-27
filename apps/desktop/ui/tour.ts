import { element } from "./dom.ts";
import type { Language } from "./texts.ts";
import { welcomeTexts } from "./welcometexts.ts";

/** What each step points at. The first one waits for the user to try it. */
const TARGETS = ["#quick-inputs .group:first-of-type .row:first-child", "#results", "#next-steps", "#help-place"];

/** Four hints beside the real controls. The app stays usable all the time. */
export class Tour {
  #step = -1;
  #language: Language = "de";
  readonly #card = element("div", { id: "tour", hidden: true, role: "dialog" });
  readonly #ring = element("div", { id: "tour-ring", hidden: true });
  #spanAtStart = "";

  constructor() {
    document.body.append(this.#ring, this.#card);
    new ResizeObserver(() => this.#place()).observe(document.body);
    document.addEventListener("change", (e) => {
      if (this.#step !== 0) return;
      const input = document.querySelector<HTMLInputElement>(`${TARGETS[0]} input`);
      if (input && e.target === input && input.value !== this.#spanAtStart) setTimeout(() => this.#show(1), 500);
    });
  }

  get isOn(): boolean {
    return this.#step >= 0;
  }

  start(language: Language): void {
    this.#language = language;
    requestAnimationFrame(() => {
      this.#spanAtStart = document.querySelector<HTMLInputElement>(`${TARGETS[0]} input`)?.value ?? "";
      this.#show(0);
    });
  }

  stop(): void {
    this.#step = -1;
    this.#card.hidden = this.#ring.hidden = true;
  }

  translate(language: Language): void {
    this.#language = language;
    if (this.isOn) requestAnimationFrame(() => this.#show(this.#step));
  }

  /** Call this after the page changed. A step without a visible control ends the tour, because the user already went on. */
  follow(): void {
    if (this.isOn) requestAnimationFrame(() => this.#place());
  }

  #show(step: number): void {
    const { tour: t, next, back } = welcomeTexts[this.#language];
    const text = t.steps[step];
    if (!text) return this.stop();
    this.#step = step;
    const button = (textContent: string, action: () => void, className = "") => {
      const node = element("button", { type: "button", textContent, className });
      node.addEventListener("click", action);
      return node;
    };
    const isLast = step === t.steps.length - 1;
    this.#card.ariaLabel = text.title;
    this.#card.replaceChildren(
      element("small", { textContent: t.count(step + 1, t.steps.length) }),
      element("b", { textContent: text.title }),
      element("p", { textContent: text.text }),
      element(
        "div",
        { className: "buttons" },
        ...(isLast ? [] : [button(t.skip, () => this.stop())]),
        ...(step > 0 ? [button(back, () => this.#move(-1))] : []),
        button(isLast ? t.done : next, () => (isLast ? this.stop() : this.#move(1)), "primary"),
      ),
    );
    this.#card.hidden = this.#ring.hidden = false;
    this.#place();
  }

  /** Skips steps whose control is not in the current view. */
  #move(direction: 1 | -1): void {
    let step = this.#step + direction;
    while (TARGETS[step] && !isVisible(TARGETS[step]!)) step += direction;
    if (TARGETS[step]) this.#show(step);
    else if (direction === 1) this.stop();
  }

  #place(): void {
    if (!this.isOn) return;
    const target = document.querySelector(TARGETS[this.#step]!);
    const box = target?.getBoundingClientRect();
    if (!box || box.width === 0) return this.stop();
    const { left, top } = box;
    const frame = { width: window.innerWidth, height: window.innerHeight };
    Object.assign(this.#ring.style, { left: `${left - 4}px`, top: `${top - 4}px`, width: `${box.width + 8}px`, height: `${box.height + 8}px` });
    const { offsetWidth: width, offsetHeight: height } = this.#card;
    const gap = 16;
    const fitsLeft = left > width + gap && box.height < 200 && box.width < frame.width / 2;
    let x = fitsLeft ? left - width - gap : left + 14;
    let y = fitsLeft ? top : top - height - gap;
    x = Math.max(12, Math.min(x, frame.width - width - 12));
    y = Math.max(12, Math.min(y, frame.height - height - 12));
    Object.assign(this.#card.style, { left: `${x}px`, top: `${y}px` });
  }
}

function isVisible(selector: string): boolean {
  return (document.querySelector(selector)?.getBoundingClientRect().width ?? 0) > 0;
}
