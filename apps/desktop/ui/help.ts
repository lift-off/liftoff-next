import { byId, element } from "./dom.ts";
import { markdownElements, parseMarkdown, plainText } from "./markdown.ts";
import type { Block } from "./markdown.ts";
import type { View } from "./model.ts";
import type { Language, Term, Texts } from "./texts.ts";

/** In the order of the contents. Each page is a file in `help/de` and `help/en`. */
export const HELP_PAGES = [
  "first-steps",
  "shape",
  "center-of-gravity",
  "performance",
  "airfoils",
  "spar",
  "wing-joiner",
  "reports",
  "files",
  "calculation",
] as const;

export type HelpPageName = (typeof HELP_PAGES)[number];

/** A page, with the anchor of a heading if needed. */
export type HelpTarget = HelpPageName | `${HelpPageName}#${string}`;

export const VIEW_HELP: Record<View, HelpTarget> = {
  form: "shape",
  centerOfGravity: "center-of-gravity",
  performance: "performance",
  spar: "spar",
  wingJoiner: "wing-joiner",
};

export const TERM_HELP: Record<Term, HelpTarget> = {
  airfoil: "airfoils#choose",
  positionMm: "shape#position",
  chordMm: "shape#chord",
  sweepOffsetMm: "shape#sweep",
  thicknessPercent: "shape#thickness",
  sparWidthMm: "spar#width",
  distanceFromWingMm: "shape#tail",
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
};

const OPEN_HELP = "openhelp";

/** Anything in the window can open the help. */
export function openHelp(target: HelpTarget): void {
  document.dispatchEvent(new CustomEvent(OPEN_HELP, { detail: target }));
}

/** A small button that shows a short explanation and leads to the long one. */
export function infoButton(t: Texts, term: Term): HTMLButtonElement {
  const [name, explanation] = t.terms[term] as [string, string];
  const button = element("button", { type: "button", className: "info", textContent: "i", ariaLabel: t.explain(name) });
  button.addEventListener("click", () => {
    const popover = byId("explanation");
    const more = element("button", { type: "button", className: "link", textContent: t.help.more });
    more.addEventListener("click", () => {
      popover.hidePopover();
      openHelp(TERM_HELP[term]);
    });
    popover.replaceChildren(element("b", { textContent: name }), element("p", { textContent: explanation }), more);
    popover.showPopover();
    const anchor = button.getBoundingClientRect();
    const box = popover.getBoundingClientRect();
    const left = Math.min(anchor.left, window.innerWidth - box.width - 12);
    const below = anchor.bottom + 8;
    const top = below + box.height > window.innerHeight - 12 ? anchor.top - box.height - 8 : below;
    popover.style.left = `${Math.max(12, left)}px`;
    popover.style.top = `${top}px`;
    more.focus({ preventScroll: true });
  });
  return button;
}

/** Opens the help for the page that shows the button. */
export function helpButton(t: Texts, target: HelpTarget): HTMLButtonElement {
  const button = element("button", { type: "button", className: "icon help-button", textContent: "?", title: t.help.open, ariaLabel: t.help.open });
  button.addEventListener("click", () => openHelp(target));
  return button;
}

type Shown = { page: HelpPageName; anchor?: string | undefined } | "contents" | "terms";

/** Shows the help next to the sidebar, so that the inputs on the right stay free. */
export class HelpPane {
  readonly #root: HTMLElement;
  readonly #toolbar = element("header", { className: "toolbar" });
  readonly #body = element("div", { className: "help-body", tabIndex: 0 });
  readonly #search = element("input", { type: "search" });
  readonly #pages = new Map<Language, Promise<Map<HelpPageName, Block[]>>>();
  #language: Language;
  #t: Texts;
  #shown: Shown = "contents";
  #history: Shown[] = [];
  /** Only the last request to show something counts. */
  #renders = 0;

  constructor(root: HTMLElement, language: Language, t: Texts) {
    this.#root = root;
    this.#language = language;
    this.#t = t;
    this.#toolbar.dataset["tauriDragRegion"] = "";
    root.append(this.#toolbar, this.#body);
    this.#search.addEventListener("input", () => void this.#renderContents());
    root.addEventListener("keydown", (e) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      this.close();
    });
    document.addEventListener(OPEN_HELP, (e) => this.open((e as CustomEvent<HelpTarget>).detail));
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  open(target: HelpTarget): void {
    if (!this.isOpen) this.#history = [];
    this.#root.hidden = false;
    this.#show(parseTarget(target));
    this.#body.focus({ preventScroll: true });
  }

  close(): void {
    this.#root.hidden = true;
  }

  translate(language: Language, t: Texts): void {
    this.#language = language;
    this.#t = t;
    if (this.isOpen) void this.#render();
  }

  #show(next: Shown): void {
    if (JSON.stringify(next) !== JSON.stringify(this.#shown)) this.#history.push(this.#shown);
    this.#shown = next;
    void this.#render();
  }

  #back(): void {
    this.#shown = this.#history.pop() ?? "contents";
    void this.#render();
  }

  #load(): Promise<Map<HelpPageName, Block[]>> {
    const language = this.#language;
    const known = this.#pages.get(language);
    if (known) return known;
    const pages = Promise.all(
      HELP_PAGES.map(async (page) => {
        const response = await fetch(`help/${language}/${page}.md`);
        return [page, parseMarkdown(await response.text())] as const;
      }),
    ).then((entries) => new Map(entries));
    this.#pages.set(language, pages);
    return pages;
  }

  async #render(): Promise<void> {
    const t = this.#t.help;
    this.#root.ariaLabel = t.title;
    const button = (textContent: string, label: string, action: () => void) => {
      const result = element("button", { type: "button", className: "icon", textContent, title: label, ariaLabel: label });
      result.addEventListener("click", action);
      return result;
    };
    const back = button("‹", t.back, () => this.#back());
    back.disabled = this.#history.length === 0;
    const contents = element("button", { type: "button", textContent: t.contents, ariaPressed: String(this.#shown === "contents") });
    contents.addEventListener("click", () => this.#show("contents"));
    this.#toolbar.replaceChildren(back, contents, element("span", { className: "spacer" }), button("×", t.close, () => this.close()));

    if (this.#shown === "contents") await this.#renderContents();
    else if (this.#shown === "terms") this.#renderTerms();
    else await this.#renderPage(this.#shown);
  }

  async #renderPage({ page, anchor }: { page: HelpPageName; anchor?: string | undefined }): Promise<void> {
    const render = ++this.#renders;
    const blocks = (await this.#load()).get(page)!;
    if (render !== this.#renders) return;
    const follow = (link: string) => this.#show(parseTarget(link.replace(".md", "") as HelpTarget));
    this.#body.replaceChildren(...markdownElements(blocks, follow));
    this.#body.scrollTop = 0;
    if (anchor !== undefined) this.#body.querySelector(`[data-anchor="${anchor}"]`)?.scrollIntoView();
  }

  async #renderContents(): Promise<void> {
    const render = ++this.#renders;
    const pages = await this.#load();
    if (render !== this.#renders) return;
    const t = this.#t.help;
    this.#search.placeholder = t.search;
    this.#search.ariaLabel = t.search;
    const wanted = this.#search.value.toLowerCase().split(/\s+/).filter(Boolean);
    const entry = (title: string, text: string, target: Shown) => {
      const button = element("button", { type: "button", className: "help-entry" }, element("b", { textContent: title }), element("span", { textContent: text }));
      button.addEventListener("click", () => this.#show(target));
      return button;
    };
    const entries =
      wanted.length > 0
        ? findSections(pages, wanted).map(({ page, title, text, anchor }) => entry(title, text, { page, anchor }))
        : [
            ...[...pages].map(([page, blocks]) => {
              const [title, first] = blocks;
              return entry(blockText(title!), first ? blockText(first) : "", { page });
            }),
            entry(t.terms, t.termsHint, "terms"),
          ];
    const content = entries.length > 0 ? entries : [element("p", { textContent: t.nothingFound })];
    const hadFocus = document.activeElement === this.#search;
    this.#body.replaceChildren(this.#search, ...content);
    this.#body.scrollTop = 0;
    if (hadFocus) this.#search.focus();
  }

  #renderTerms(): void {
    this.#renders++;
    const { terms, help } = this.#t;
    const names = (Object.keys(terms) as Term[]).sort((a, b) => terms[a][0]!.localeCompare(terms[b][0]!, this.#language));
    const list = names.flatMap((term) => {
      const [name, explanation] = terms[term];
      const link = element("button", { type: "button", className: "link", textContent: help.more });
      link.addEventListener("click", () => this.#show(parseTarget(TERM_HELP[term])));
      return [element("h3", { textContent: name! }), element("p", {}, `${explanation} `, link)];
    });
    this.#body.replaceChildren(element("h1", { textContent: help.terms }), ...list);
    this.#body.scrollTop = 0;
  }
}

export function parseTarget(target: HelpTarget): { page: HelpPageName; anchor?: string | undefined } {
  const [page, anchor] = target.split("#");
  return { page: page as HelpPageName, anchor };
}

function blockText(block: Block): string {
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
