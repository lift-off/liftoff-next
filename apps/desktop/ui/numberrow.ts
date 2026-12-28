import { element } from "./dom.ts";
import type { Range, Variant } from "./model.ts";
import { parseNumber } from "./texts.ts";
import type { Texts } from "./texts.ts";

/** One number that the user can type or change with the arrow keys. */
export interface NumberInput<T = Variant> {
  name: string;
  unit: string;
  step: number;
  decimals: number;
  caption: HTMLElement;
  t: Texts;
  /** What holds the number. */
  source(): T;
  value(source: T): number | undefined;
  range(source: T): Range;
  apply(source: T, value: number): T;
  /** Steps with the same `session` belong to one undo step. */
  change(source: T, session: string): void;
  format(value: number, decimals: number): string;
}

export interface NumberRow {
  row: HTMLElement;
  input: HTMLInputElement;
  /** Shows the present value, but never replaces what the user is typing. */
  refresh(): void;
  /** Ends typing. */
  leave(): void;
}

let sessions = 0;

export function numberRow<T = Variant>(options: NumberInput<T>): NumberRow {
  const { name, unit, step, decimals, caption, t, source, format } = options;
  const input = element("input", { type: "text", inputMode: "decimal", autocomplete: "off", ariaLabel: unit ? `${name}, ${unit}` : name });
  const problem = element("small", { hidden: true });
  let session = "";
  /** Every step counts from here, so that rounding does not add up. */
  let beforeSession = source();
  let entered: number | undefined;

  const refresh = () => {
    const [min, max] = options.range(source());
    input.disabled = min === max;
    if (session) return;
    const value = options.value(source());
    input.value = value === undefined ? "" : format(value, decimals);
    input.ariaInvalid = null;
    problem.hidden = true;
  };
  const enter = (value: number | undefined) => {
    if (!session) {
      session = `number-${++sessions}`;
      beforeSession = source();
    }
    const [min, max] = options.range(beforeSession);
    const isValid = value !== undefined && value >= min && value <= max;
    entered = isValid ? value : undefined;
    input.ariaInvalid = isValid ? null : "true";
    problem.hidden = isValid;
    problem.textContent = t.range(format(min, decimals), format(max, decimals));
    // Without this, typing 9999 would leave 999 or 99 behind.
    options.change(isValid ? options.apply(beforeSession, value) : beforeSession, session);
  };
  const leave = () => {
    session = "";
    entered = undefined;
    refresh();
  };

  input.addEventListener("input", () => enter(parseNumber(input.value)));
  input.addEventListener("focus", () => input.select());
  // Otherwise WebKit replaces the selection with a cursor when the click ends.
  input.addEventListener("mousedown", (e) => {
    if (document.activeElement === input) return;
    e.preventDefault();
    input.focus();
  });
  input.addEventListener("blur", leave);
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      leave();
      input.select();
    }
    const direction = { ArrowUp: 1, ArrowDown: -1 }[e.key];
    const current = entered ?? options.value(source());
    if (!direction || current === undefined) return;
    e.preventDefault();
    const [min, max] = options.range(source());
    const next = Math.min(max, Math.max(min, Number((current + direction * step * (e.shiftKey ? 10 : 1)).toFixed(6))));
    enter(next);
    input.value = format(next, decimals);
  });

  const box = element("span", { className: "field" }, input, element("i", { textContent: unit }));
  return { row: element("div", { className: "row" }, caption, box, problem), input, refresh, leave };
}
