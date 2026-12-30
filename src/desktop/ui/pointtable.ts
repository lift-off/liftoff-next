import { element } from "./dom.ts";
import { parseNumber } from "./texts.ts";

export type Point = [number, number];

export interface PointTableOptions {
  headers: [string, string];
  /** The table shows the values times these. */
  factors: [number, number];
  /** Where a new row comes from. */
  between(before: Point | undefined, after: Point | undefined): Point;
  format(value: number): string;
  changed(points: Point[]): void;
  selected(index: number): void;
}

/** Pairs of numbers that the user can change, insert and delete. */
export class PointTable {
  readonly node = element("div", { className: "point-table" });
  readonly #options: PointTableOptions;
  readonly #rows = element("div");
  #points: Point[] = [];
  #index = 0;

  constructor(options: PointTableOptions) {
    this.#options = options;
    const header = element("div", { className: "point-header" }, ...options.headers.map((textContent) => element("span", { textContent })));
    this.node.append(header, this.#rows);
    this.#rows.addEventListener("focusin", (e) => {
      const row = (e.target as HTMLElement).closest(".point-row");
      if (row) this.#select([...this.#rows.children].indexOf(row));
    });
    this.#rows.addEventListener("keydown", (e) => {
      const direction = { ArrowUp: -1, ArrowDown: 1, Enter: 1 }[e.key];
      if (!direction || !(e.target instanceof HTMLInputElement)) return;
      e.preventDefault();
      const row = this.#rows.children[this.#index + direction];
      const column = [...e.target.parentElement!.children].indexOf(e.target);
      if (row) (row.children[column] as HTMLInputElement).select();
      else e.target.blur();
    });
  }

  get index(): number {
    return this.#index;
  }

  /** `index` stays inside the points. */
  show(points: Point[], index = this.#index): void {
    this.#points = points;
    this.#index = Math.max(0, Math.min(index, points.length - 1));
    this.#rows.replaceChildren(...points.map((_, i) => this.#row(i)));
    this.#mark();
  }

  /** Selects a point from outside, for example from the drawing. */
  select(index: number): void {
    this.#select(index);
    this.#rows.children[index]?.scrollIntoView({ block: "nearest" });
  }

  /** Changes one point from outside. */
  replace(index: number, point: Point): void {
    this.#points = this.#points.with(index, point);
    this.#rows.children[index]?.replaceWith(this.#row(index));
    this.#mark();
  }

  insert(): void {
    const { between, changed } = this.#options;
    const at = this.#points.length === 0 ? 0 : this.#index + 1;
    const point = between(this.#points[at - 1], this.#points[at]);
    this.show(this.#points.toSpliced(at, 0, point), at);
    changed(this.#points);
    (this.#rows.children[at]?.firstElementChild as HTMLInputElement | null)?.select();
  }

  delete(): void {
    if (this.#points.length === 0) return;
    this.show(this.#points.toSpliced(this.#index, 1));
    this.#options.changed(this.#points);
    this.#options.selected(this.#index);
  }

  #select(index: number): void {
    this.#index = index;
    this.#mark();
    this.#options.selected(index);
  }

  #mark(): void {
    [...this.#rows.children].forEach((row, i) => row.classList.toggle("selected", i === this.#index));
  }

  #row(index: number): HTMLElement {
    const { headers, factors, format, changed } = this.#options;
    const inputs = ([0, 1] as const).map((column) => {
      const text = () => format(this.#points[index]![column] * factors[column]);
      const input = element("input", { type: "text", inputMode: "decimal", autocomplete: "off", value: text(), ariaLabel: headers[column] });
      input.addEventListener("change", () => {
        const value = parseNumber(input.value);
        // The table shows rounded numbers, so only a new text is a change.
        if (value !== undefined && input.value !== text()) {
          const point: Point = [...this.#points[index]!];
          point[column] = value / factors[column];
          this.#points = this.#points.with(index, point);
          changed(this.#points);
        }
        input.value = text();
      });
      return input;
    });
    return element("div", { className: "point-row" }, ...inputs);
  }
}
