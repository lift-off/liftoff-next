import { helpTarget, onHelp } from "./backend.ts";
import { element } from "./dom.ts";
import { HELP_PAGES, TERM_HELP, blockText, findSections, parseTarget } from "./help.ts";
import type { HelpPageName, HelpTarget } from "./help.ts";
import { markdownElements, parseMarkdown } from "./markdown.ts";
import type { Block } from "./markdown.ts";
import { runSmallWindow } from "./smallwindow.ts";
import type { Language, Term, Texts } from "./texts.ts";

type Shown = { page: HelpPageName; anchor?: string | undefined } | "contents" | "terms";

class HelpView {
  readonly #toolbar = element("header", { className: "toolbar" });
  readonly #body = element("div", { className: "help-body", tabIndex: 0 });
  readonly #search = element("input", { type: "search" });
  readonly #pages = new Map<Language, Promise<Map<HelpPageName, Block[]>>>();
  #language: Language;
  #t: Texts;
  #shown: Shown | undefined;
  #history: Shown[] = [];
  /** Only the last request to show something counts. */
  #renders = 0;

  constructor(root: HTMLElement, language: Language, t: Texts) {
    this.#language = language;
    this.#t = t;
    this.#toolbar.dataset["tauriDragRegion"] = "";
    root.append(this.#toolbar, this.#body);
    this.#search.addEventListener("input", () => void this.#renderContents());
  }

  open(target: HelpTarget): void {
    this.#show(parseTarget(target));
    this.#body.focus({ preventScroll: true });
  }

  /** Shows the page for the new view of the main window. The first steps stay, because they lead through several views. */
  follow(target: HelpTarget): void {
    const isGuide = typeof this.#shown === "object" && this.#shown.page === "first-steps";
    if (!isGuide) this.#show(parseTarget(target));
  }

  translate(language: Language, t: Texts): void {
    if (language === this.#language) return;
    this.#language = language;
    this.#t = t;
    void this.#render();
  }

  #show(next: Shown): void {
    if (this.#shown !== undefined && JSON.stringify(next) !== JSON.stringify(this.#shown)) this.#history.push(this.#shown);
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
    const back = element("button", { type: "button", className: "icon", textContent: "‹", title: t.back, ariaLabel: t.back });
    back.addEventListener("click", () => this.#back());
    back.disabled = this.#history.length === 0;
    const contents = element("button", { type: "button", textContent: t.contents, ariaPressed: String(this.#shown === "contents") });
    contents.addEventListener("click", () => this.#show("contents"));
    this.#toolbar.replaceChildren(back, contents);

    if (this.#shown === "contents") await this.#renderContents();
    else if (this.#shown === "terms") this.#renderTerms();
    else if (this.#shown !== undefined) await this.#renderPage(this.#shown);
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

let view: HelpView | undefined;
let first: HelpTarget | undefined;

// Listens before it asks, so that no request gets lost while the window opens.
await onHelp(({ target, isFollowing }) => {
  if (!view) first = target;
  else if (isFollowing) view.follow(target);
  else view.open(target);
});
const asked = await helpTarget();
await runSmallWindow((_, t, language) => {
  document.title = t.help.title;
  if (view) {
    view.translate(language, t);
    return;
  }
  view = new HelpView(document.body, language, t);
  view.open(first ?? asked);
});
