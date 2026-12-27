import { element } from "./dom.ts";
import type { Texts } from "./texts.ts";

export type Overview = "models" | "airfoils";

/** Switches between the two pages that need no open model. */
export function overviewSwitch(t: Texts, shown: Overview, showOther: () => void): HTMLElement {
  return element(
    "div",
    { className: "segments overview-switch", role: "group" },
    ...(["models", "airfoils"] as const).map((overview) => {
      const button = element("button", { type: "button", textContent: t[overview], ariaPressed: String(overview === shown) });
      if (overview !== shown) button.addEventListener("click", showOther);
      return button;
    }),
  );
}
