import type { ComparedVariant } from "../../desktop/ui/comparison.ts";
import { texts } from "../../desktop/ui/texts.ts";
import type { Language, Texts } from "../../desktop/ui/texts.ts";

declare global {
  interface MessageHandlers {
    liftoff: { postMessage(message: string): void };
  }
  interface Window {
    webkit: { messageHandlers: MessageHandlers };
    /** The app calls this for every change. */
    show(options: Options, results: string): void;
  }
}

/** What the app tells every page. */
export interface Options {
  language: Language;
  /** For numbers and dates. */
  locale: string;
  isBlueprint: boolean;
  /** Only for the report and the comparison. */
  modelName: string;
  calculationMode: "modern" | "classic";
  /** The name of the report or the page of the help. */
  subject: string;
  is3d: boolean;
}

/** From `resultsForPages` in the Rust code. */
export interface Results {
  variants: ComparedVariant[];
  /** Index in `variants`. */
  shown: number;
  rootOutline: [number, number][] | null;
}

export function onShow(render: (options: Options, t: Texts, results: string) => void): void {
  window.show = (options, results) => {
    const root = document.documentElement;
    root.lang = options.language;
    if (options.isBlueprint) root.dataset["theme"] = "blueprint";
    else delete root.dataset["theme"];
    render(options, texts[options.language], results);
    tellApp("shown");
  };
  tellApp("ready");
}

export function tellApp(message: string): void {
  window.webkit.messageHandlers.liftoff.postMessage(message);
}

/** The same rules as in the desktop app. */
export function formatFor(locale: string): (value: number, decimals?: number, minDecimals?: number) => string {
  return (value, decimals = 1, minDecimals = 0) =>
    // Adding 0 turns -0 into 0.
    (Number(value.toFixed(decimals)) + 0).toLocaleString(locale, { minimumFractionDigits: minDecimals, maximumFractionDigits: decimals, useGrouping: false });
}
