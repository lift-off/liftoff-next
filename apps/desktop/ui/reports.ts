import type { PlanFormat } from "./backend.ts";
import { element } from "./dom.ts";
import { helpButton } from "./help.ts";
import { REPORTS, reportSheets } from "./sheets.ts";
import { lookButtons } from "./modelview.ts";
import type { Report, ReportInput } from "./sheets.ts";

const PLAN_FORMATS: PlanFormat[] = ["page", "sheets", "airfoilTemplates", "dxf"];

export interface ReportPageEvents {
  close(): void;
  /** `sheeting` is what the user typed. */
  savePlan(format: PlanFormat, sheeting: string): void;
}

/** Shows the reports as they look on paper. */
export class ReportPage {
  readonly #root: HTMLElement;
  readonly #events: ReportPageEvents;
  readonly #toolbar = element("header", { className: "toolbar" });
  readonly #list = element("nav", { className: "report-list" });
  readonly #sheets = element("div", { className: "sheets", tabIndex: 0 });
  readonly #sheeting = element("input", { type: "text", inputMode: "decimal", autocomplete: "off", value: "0" });
  #input: ReportInput | undefined;
  #selected: Report | "all" = "design";

  constructor(root: HTMLElement, events: ReportPageEvents) {
    this.#root = root;
    this.#events = events;
    this.#toolbar.dataset["tauriDragRegion"] = "";
    root.append(this.#toolbar, element("div", { className: "workspace" }, this.#list, this.#sheets));
    root.addEventListener("keydown", (e) => {
      if (e.key === "Escape") this.#events.close();
    });
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  open(input: ReportInput): void {
    this.#root.hidden = false;
    this.update(input);
    this.#list.querySelector<HTMLElement>("[aria-pressed=true]")?.focus();
  }

  close(): void {
    this.#root.hidden = true;
  }

  update(input: ReportInput): void {
    this.#input = input;
    const { t, modelName } = input;
    const back = element("button", { type: "button", textContent: t.backTo(modelName) });
    back.addEventListener("click", () => this.#events.close());
    const print = element("button", { type: "button", className: "primary", textContent: t.reports.print });
    print.addEventListener("click", () => this.print());
    this.#toolbar.replaceChildren(element("h1", { textContent: t.reports.title }), element("span", { className: "spacer" }), print, back, helpButton(t, "reports"));
    this.#list.ariaLabel = t.reports.title;
    this.#render();
  }

  /** Prints what the preview shows. The dialog of the system can also save it as PDF. */
  print(): void {
    window.print();
  }

  #render(): void {
    const input = this.#input!;
    const { t } = input;
    const buttons = [...REPORTS, "all" as const].map((report) => {
      const textContent = report === "all" ? t.reports.all : t.reports.names[report];
      const button = element("button", { type: "button", textContent, ariaPressed: String(report === this.#selected) });
      button.addEventListener("click", () => {
        this.#selected = report;
        this.#render();
        this.#sheets.scrollTop = 0;
      });
      return button;
    });
    const { look } = input;
    const showsModel = this.#selected === "all" || this.#selected === "design";
    const showsPlan = this.#selected === "all" || this.#selected === "plan";
    const switchLook = element("div", { className: "segments", role: "group", ariaLabel: t.look }, ...lookButtons(t, look.is3d, (is3d) => {
      look.is3d = is3d;
      this.#render();
    }));
    const lookOfModel = [element("h2", { textContent: t.look }), switchLook, ...(look.is3d ? [element("p", { className: "note", textContent: t.reports.turnHint })] : [])];
    const hadFocus = this.#list.contains(document.activeElement);
    this.#list.replaceChildren(...buttons, ...(showsModel ? lookOfModel : []), ...(showsPlan ? this.#fullSizePlan() : []), element("p", { className: "note", textContent: t.reports.pdfHint }));
    if (hadFocus) this.#list.querySelector<HTMLElement>("[aria-pressed=true]")?.focus();
    const shown = this.#selected === "all" ? REPORTS : [this.#selected];
    this.#sheets.replaceChildren(...shown.flatMap((report) => reportSheets(report, input)));
  }

  /** The files to build from. The preview shows only the overview. */
  #fullSizePlan(): HTMLElement[] {
    const t = this.#input!.t.reports.fullSize;
    const buttons = PLAN_FORMATS.map((format) => {
      const button = element("button", { type: "button", textContent: t.formats[format] });
      button.addEventListener("click", () => this.#events.savePlan(format, this.#sheeting.value));
      return button;
    });
    const sheeting = element("label", {}, element("span", { textContent: t.sheeting }), this.#sheeting, "mm");
    return [
      element("h2", { textContent: t.title }),
      element("p", { className: "note", textContent: t.hint }),
      element("div", { className: "plan-files" }, ...buttons, sheeting),
      element("p", { className: "note", textContent: t.sheetingHint }),
    ];
  }
}
