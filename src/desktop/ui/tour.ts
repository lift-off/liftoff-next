import { element } from "./dom.ts";
import type { View } from "./model.ts";
import type { Language } from "./texts.ts";
import { welcomeTexts } from "./welcometexts.ts";

interface Step {
  /** The step belongs to this view. Without one, it fits every view. */
  view?: View;
  target: string;
  /** The user can try it. Then the tour goes on by itself. */
  isTask?: boolean;
}

/** In the order of the texts. */
const STEPS: Step[] = [
  { view: "design", target: "#view-title" },
  { view: "design", target: "#model-name", isTask: true },
  { view: "design", target: "#quick-inputs .group:first-of-type .row:first-child", isTask: true },
  { view: "design", target: "#results" },
  { view: "form", target: "#inspector" },
  { view: "centerOfGravity", target: "#panel" },
  { view: "performance", target: "#panel" },
  { view: "testFlight", target: "#flight-inputs" },
  { view: "spar", target: "#inspector" },
  { view: "wingJoiner", target: "#inspector" },
  { target: "#show-reports" },
  { target: "#show-airfoils" },
  { target: "#help-place" },
];

export interface TourEvents {
  /** `undefined` while another page covers the model. */
  view(): View | undefined;
  showView(view: View): void;
  askForName(): void;
}

/** Hints beside the real controls, on every page of a model. The app stays usable all the time. */
export class Tour {
  readonly #events: TourEvents;
  #step = -1;
  #language: Language = "de";
  readonly #card = element("div", { id: "tour", hidden: true, role: "dialog" });
  readonly #ring = element("div", { id: "tour-ring", hidden: true });
  #valueBefore = "";

  constructor(events: TourEvents) {
    this.#events = events;
    document.body.append(this.#ring, this.#card);
    new ResizeObserver(() => this.#place()).observe(document.body);
    document.addEventListener("change", (e) => {
      const step = this.#step;
      const input = this.#taskInput();
      if (!input || e.target !== input || input.value === this.#valueBefore) return;
      setTimeout(() => {
        if (this.#step === step) this.#show(step + 1);
      }, 500);
    });
  }

  get isOn(): boolean {
    return this.#step >= 0;
  }

  start(language: Language): void {
    this.#language = language;
    this.#show(0);
  }

  stop(): void {
    this.#step = -1;
    this.#card.hidden = this.#ring.hidden = true;
  }

  translate(language: Language): void {
    this.#language = language;
    if (this.isOn) this.#show(this.#step);
  }

  /** Call this after the page changed. The tour goes along when the user opens another view. */
  follow(): void {
    if (!this.isOn) return;
    requestAnimationFrame(() => {
      const view = this.#events.view();
      const wanted = STEPS[this.#step]?.view;
      if (view && wanted && view !== wanted) this.#show(STEPS.findIndex((step) => step.view === view));
      else this.#place();
    });
  }

  #taskInput(): HTMLInputElement | null {
    const step = STEPS[this.#step];
    return step?.isTask ? document.querySelector<HTMLInputElement>(`${step.target} input`) : null;
  }

  #show(index: number): void {
    const { tour: t, next, back } = welcomeTexts[this.#language];
    const text = t.steps[index];
    const step = STEPS[index];
    if (!text || !step) return this.stop();
    this.#step = index;
    const view = this.#events.view();
    if (step.view ? view !== step.view : !isVisible(step.target)) this.#events.showView(step.view ?? "design");

    const button = (textContent: string, action: () => void, className = "") => {
      const node = element("button", { type: "button", textContent, className });
      node.addEventListener("click", action);
      return node;
    };
    const isLast = index === STEPS.length - 1;
    const finish = () => {
      this.stop();
      this.#events.showView("design");
    };
    this.#card.ariaLabel = text.title;
    this.#card.replaceChildren(
      element("small", { textContent: t.count(index + 1, STEPS.length) }),
      element("b", { textContent: text.title }),
      element("p", { textContent: text.text }),
      element(
        "div",
        { className: "buttons" },
        ...(isLast ? [] : [button(t.skip, () => this.stop())]),
        ...(index > 0 ? [button(back, () => this.#show(index - 1))] : []),
        button(isLast ? t.done : next, () => (isLast ? finish() : this.#show(index + 1)), "primary"),
      ),
    );
    requestAnimationFrame(() => {
      if (this.#step !== index) return;
      // A low window hides some buttons of the sidebar.
      document.querySelector(step.target)?.scrollIntoView({ block: "nearest" });
      this.#place();
      this.#valueBefore = this.#taskInput()?.value ?? "";
      if (step.target === "#model-name") this.#events.askForName();
    });
  }

  /** Waits unseen while another page covers the control. */
  #place(): void {
    if (!this.isOn) return;
    const { target } = STEPS[this.#step]!;
    const isHidden = !isVisible(target);
    this.#card.hidden = this.#ring.hidden = isHidden;
    if (isHidden) return;
    const box = document.querySelector(target)!.getBoundingClientRect();
    const { left, top, right } = box;
    Object.assign(this.#ring.style, { left: `${left - 4}px`, top: `${top - 4}px`, width: `${box.width + 8}px`, height: `${box.height + 8}px` });
    const { offsetWidth: width, offsetHeight: height } = this.#card;
    const gap = 16;
    const isNarrow = box.width < window.innerWidth / 3;
    let x = left + 14;
    let y = top > height + gap ? top - height - gap : top + box.height + gap;
    if (isNarrow && left > width + gap + 200) [x, y] = [left - width - gap, top];
    else if (isNarrow && left < 40) [x, y] = [right + gap, top];
    x = Math.max(12, Math.min(x, window.innerWidth - width - 12));
    y = Math.max(12, Math.min(y, window.innerHeight - height - 12));
    Object.assign(this.#card.style, { left: `${x}px`, top: `${y}px` });
  }
}

function isVisible(selector: string): boolean {
  return (document.querySelector(selector)?.getBoundingClientRect().width ?? 0) > 0;
}
