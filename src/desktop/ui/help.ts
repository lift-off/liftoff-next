import { byId, element } from "./dom.ts";
import { plainText } from "./markdown.ts";
import type { Block } from "./markdown.ts";
import type { View } from "./model.ts";
import type { Term, Texts } from "./texts.ts";

/** In the order of the contents. Each page is a file in `help/de` and `help/en`. */
export const HELP_PAGES = [
  "first-steps",
  "quick-design",
  "shape",
  "center-of-gravity",
  "performance",
  "test-flight",
  "airfoils",
  "spar",
  "wing-joiner",
  "reports",
  "files",
  "command-line",
  "calculation",
] as const;

export type HelpPageName = (typeof HELP_PAGES)[number];

/** A page, with the anchor of a heading if needed. */
export type HelpTarget = HelpPageName | `${HelpPageName}#${string}`;

export const VIEW_HELP: Record<View, HelpTarget> = {
  design: "quick-design",
  form: "shape",
  centerOfGravity: "center-of-gravity",
  performance: "performance",
  testFlight: "test-flight",
  spar: "spar",
  wingJoiner: "wing-joiner",
};

export const TERM_HELP: Record<Term, HelpTarget> = {
  airfoil: "airfoils#choose",
  wingspanMm: "quick-design#size",
  massWithoutWing: "quick-design#weight",
  positionMm: "shape#position",
  chordMm: "shape#chord",
  sweepOffsetMm: "shape#sweep",
  thicknessPercent: "shape#thickness",
  sparWidthMm: "spar#width",
  distanceFromWingMm: "shape#tail",
  vTailOpeningAngleDegrees: "shape#v-tail",
  wingLoadingGPerDm2: "performance#wing-loading",
  staticMarginPercent: "center-of-gravity#static-margin",
  liftCoefficient: "performance#lift-coefficient",
  lowestLiftCoefficient: "center-of-gravity#lift",
  highestLiftCoefficient: "center-of-gravity#lift",
  sparLiftCoefficient: "spar#load",
  sparSpeedMPerS: "spar#load",
  centerOfPressure: "center-of-gravity#center-of-pressure",
  decalage: "center-of-gravity#decalage",
  neutralPointMethods: "center-of-gravity#methods",
  meanAerodynamicChord: "center-of-gravity#mean-chord",
  tailArm: "center-of-gravity#tail-arm",
  speed: "performance#speed",
  reynolds: "airfoils#reynolds",
  reynoldsNumber: "airfoils#reynolds",
  dragCoefficient: "performance#drag",
  glideRatio: "performance#glide-ratio",
  sinkRate: "performance#sink-rate",
  performanceIndex: "performance#index",
  rovings: "spar#caps",
  sparCap: "spar#caps",
  shearWeb: "spar#web",
  shearWebThickness: "spar#web",
  bendingMoment: "spar#moment",
  shearForce: "spar#web",
  coreShearCapacity: "spar#web",
  joiner: "wing-joiner",
  stabilityLevel: "center-of-gravity#level",
  centerOfGravityMm: "center-of-gravity",
  neutralPointMm: "center-of-gravity#neutral-point",
  massG: "performance#weight",
  areaDm2: "shape#area",
  aspectRatio: "shape#aspect-ratio",
  bestGlideRatio: "performance#glide-ratio",
  startMode: "test-flight#start",
  trialCenterOfGravity: "test-flight#settings",
  trimLift: "test-flight#figures",
  flightMargin: "test-flight#figures",
  adoptedBalance: "test-flight#adopt",
};

const OPEN_HELP = "openhelp";

/** Anything in the window can open the help. */
export function openHelp(target: HelpTarget): void {
  document.dispatchEvent(new CustomEvent(OPEN_HELP, { detail: target }));
}

export function onOpenHelp(handler: (target: HelpTarget) => void): void {
  document.addEventListener(OPEN_HELP, (e) => handler((e as CustomEvent<HelpTarget>).detail));
}

/** A small button that shows a short explanation and leads to the long one. */
export function infoButton(t: Texts, term: Term): HTMLButtonElement {
  const [name, explanation] = t.terms[term] as [string, string];
  const button = element("button", { type: "button", className: "info", textContent: "i", ariaLabel: t.explain(name) });
  button.addEventListener("click", () => showExplanation(t, term, name, explanation, button));
  return button;
}

let closeExplanation = () => {};

/** Without the Popover API, which web views before Safari 17 do not have. */
function showExplanation(t: Texts, term: Term, name: string, explanation: string, button: HTMLElement): void {
  closeExplanation();
  const bubble = byId("explanation");
  const closing = new AbortController();
  closeExplanation = () => {
    closing.abort();
    bubble.hidden = true;
  };
  const more = element("button", { type: "button", className: "link", textContent: t.help.more });
  more.addEventListener("click", () => {
    closeExplanation();
    openHelp(TERM_HELP[term]);
  });
  bubble.replaceChildren(element("b", { textContent: name }), element("p", { textContent: explanation }), more);
  bubble.hidden = false;
  const anchor = button.getBoundingClientRect();
  const box = bubble.getBoundingClientRect();
  const left = Math.min(anchor.left, window.innerWidth - box.width - 12);
  const below = anchor.bottom + 8;
  const top = below + box.height > window.innerHeight - 12 ? anchor.top - box.height - 8 : below;
  bubble.style.left = `${Math.max(12, left)}px`;
  bubble.style.top = `${top}px`;
  more.focus({ preventScroll: true });

  const options = { signal: closing.signal, capture: true };
  document.addEventListener("pointerdown", (e) => bubble.contains(e.target as Node) || closeExplanation(), options);
  document.addEventListener("keydown", (e) => {
    if (e.key !== "Escape") return;
    // Otherwise Escape also closes the page behind it.
    e.preventDefault();
    e.stopPropagation();
    closeExplanation();
    button.focus({ preventScroll: true });
  }, options);
}

/** Opens the help for the page that shows the button. */
export function helpButton(t: Texts, target: HelpTarget): HTMLButtonElement {
  const button = element("button", { type: "button", className: "icon help-button", textContent: "?", title: t.help.open, ariaLabel: t.help.open });
  button.addEventListener("click", () => openHelp(target));
  return button;
}

export function parseTarget(target: HelpTarget): { page: HelpPageName; anchor?: string | undefined } {
  const [page, anchor] = target.split("#");
  return { page: page as HelpPageName, anchor };
}

export function blockText(block: Block): string {
  if (block.kind === "list") return plainText(block.items.join(" "));
  if (block.kind === "table") return plainText(block.rows.flat().join(" "));
  return plainText(block.text);
}

interface FoundSection {
  page: HelpPageName;
  title: string;
  text: string;
  anchor: string | undefined;
}

/** The parts between two headings that contain all words. Hits in a heading come first. */
export function findSections(pages: Map<HelpPageName, Block[]>, words: string[]): FoundSection[] {
  const sections: FoundSection[] = [];
  for (const [page, blocks] of pages) {
    const pageTitle = blockText(blocks[0]!);
    for (const block of blocks) {
      const text = blockText(block);
      if (block.kind !== "heading") sections.at(-1)!.text += ` ${text}`;
      else sections.push({ page, title: block.level === 1 ? pageTitle : `${pageTitle}: ${text}`, text: "", anchor: block.anchor });
    }
  }
  const has = (text: string) => words.every((word) => text.toLowerCase().includes(word));
  const hits = sections.filter(({ title, text }) => has(`${title} ${text}`));
  return [...hits.filter(({ title }) => has(title)), ...hits.filter(({ title }) => !has(title))];
}
