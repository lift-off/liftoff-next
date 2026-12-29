import type { CopiedFiles, KeyFigures, OldAirfoil, OldLiftoff, OldModel, Settings } from "./backend.ts";
import { element } from "./dom.ts";
import { isWindows } from "./preferences.ts";
import type { Variant } from "./model.ts";
import { FROM_THE_SIDE, drawModel, solidOf } from "./solid.ts";
import { problemText, texts } from "./texts.ts";
import type { Language } from "./texts.ts";
import { welcomeTexts } from "./welcometexts.ts";
import type { WelcomeTexts } from "./welcometexts.ts";

const HERO = { width: 640, height: 250, margin: 14 };
const PICTURE = { width: 240, height: 110, margin: 8 };
/** Smaller differences do not matter when building. */
const NOTABLE_MM = 0.5;
const MAX_LISTED_AIRFOILS = 5;
/** Where Windows keeps the files of the old Liftoff. */
const OLD_MODEL_FOLDER = "%APPDATA%\\LiftOff\\Models";
const OLD_AIRFOIL_FOLDER = "%CommonProgramFiles(x86)%\\STEPFOUR\\airfoils";

/** Line icons for a box of 34 by 26. */
const ICONS = {
  tour: "M3 21L24 3L30 8L10 23H3ZM19 7L25 12",
  old: "M3 22V5H13L16 9H31V22ZM17 12V19M13.5 16L17 19.5L20.5 16",
  sample: "M2 13C8 3 26 3 32 13C26 23 8 23 2 13ZM17 9a4 4 0 1 0 .01 0",
  skip: "M4 13H29M20 4L29 13L20 22",
};

type Page = "newcomer" | "locate" | "found" | "compare" | "places";

interface Found extends OldLiftoff {
  /** `undefined` while Liftoff still looks for them. */
  airfoils: OldAirfoil[] | undefined;
  /** Ends when `airfoils` is there. */
  search: Promise<void>;
}

type ShownSettings = Pick<Settings, "calculationMode" | "modelTarget">;

export interface WelcomeEvents {
  create(): void;
  sample(): void;
  /** Leads to the models. */
  finish(): void;
  /** The page is no longer visible, whatever the reason. */
  closed(): void;
  chooseTarget(): void;
  /** For the models that were just copied. */
  chooseMode(isClassic: boolean): void;
  find(): Promise<OldLiftoff | null>;
  choose(): Promise<OldLiftoff | null>;
  /** Of the files that `find` or `choose` gave last. */
  findAirfoils(ownVersion: string): Promise<OldAirfoil[]>;
  /** `models` are positions in the list. `undefined` if nothing was copied. */
  copy(models: number[], withAirfoils: boolean, ownVersion: string): Promise<CopiedFiles | undefined>;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

/** Greets a new user and brings over the models of the old Liftoff. */
export class Welcome {
  readonly #root: HTMLElement;
  readonly #events: WelcomeEvents;
  readonly #hero: Variant;
  readonly #allTexts: Record<Language, WelcomeTexts>;
  #language: Language = "de";
  #settings: ShownSettings | undefined;
  #page: Page = "newcomer";
  /** The user asked for the import, so this is no greeting. */
  #isLater = false;
  /** What the old Liftoff left on this computer. */
  #installed: Found | undefined;
  /** Liftoff still looks for the old one on this computer. */
  #isSearching = false;
  #searches = 0;
  #old: Found = { models: [], failed: [], hasAirfoils: false, airfoils: [], search: Promise.resolve() };
  #chosen = new Set<OldModel>();
  #withAirfoils = true;
  #copied: { models: OldModel[]; airfoilCount: number } | undefined;
  /** How the copied models calculate. */
  #isClassic = false;
  #isBusy = false;
  /** The chosen folder has no files of the old Liftoff. */
  #isNothingThere = false;

  constructor(root: HTMLElement, hero: Variant, events: WelcomeEvents, allTexts = welcomeTexts) {
    this.#root = root;
    this.#hero = hero;
    this.#events = events;
    this.#allTexts = allTexts;
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  update(language: Language, settings: ShownSettings): void {
    this.#language = language;
    this.#settings = settings;
    if (this.isOpen) this.#draw();
  }

  /** `isLater` leaves out the greeting and starts with the import. */
  open(isLater: boolean): void {
    this.#isLater = isLater;
    this.#installed = undefined;
    this.#copied = undefined;
    this.#root.hidden = false;
    this.#isSearching = isWindows();
    this.#go(isLater ? "locate" : "newcomer");
    void this.#searchThisComputer();
  }

  async #searchThisComputer(): Promise<void> {
    const search = ++this.#searches;
    const old = await this.#events.find().catch(() => null);
    if (search !== this.#searches) return;
    const found = old && this.#withAirfoilSearch(old);
    if (found && isEmpty(found)) await found.search;
    if (search !== this.#searches || !this.isOpen) return;
    this.#isSearching = false;
    if (found && !isEmpty(found)) this.#installed = found;
    if (this.#page === "newcomer") this.#updateOldChoice();
    if (this.#page !== "locate" || this.#isBusy) return;
    if (this.#installed) this.#take(this.#installed);
    else this.#draw();
  }

  #withAirfoilSearch(old: OldLiftoff): Found {
    const found: Found = { ...old, airfoils: old.hasAirfoils ? undefined : [], search: Promise.resolve() };
    if (!old.hasAirfoils) return found;
    const find = async () => {
      found.airfoils = await this.#events.findAirfoils(this.#texts.ownVersion).catch(() => []);
      if (this.isOpen && this.#page === "found" && this.#old === found) this.#updateFound();
    };
    found.search = find();
    return found;
  }

  get #isInstalled(): boolean {
    return this.#installed !== undefined && this.#old === this.#installed;
  }

  close(): void {
    if (!this.isOpen) return;
    this.#root.hidden = true;
    this.#searches++;
    this.#events.closed();
  }

  get #texts() {
    return this.#allTexts[this.#language];
  }

  #take(old: Found): void {
    this.#old = old;
    this.#chosen = new Set(old.models.filter(({ isPresent }) => !isPresent));
    this.#withAirfoils = true;
    this.#go("found");
  }

  #go(page: Page): void {
    this.#page = page;
    this.#isNothingThere = false;
    this.#draw();
    this.#root.scrollTop = 0;
    this.#root.querySelector("h1")?.focus();
  }

  #draw(): void {
    const pages: Record<Page, () => (HTMLElement | string)[]> = {
      newcomer: () => this.#newcomer(),
      locate: () => this.#locate(),
      found: () => this.#found(),
      compare: () => this.#compare(),
      places: () => this.#places(),
    };
    const box = element("div", { className: `welcome-box ${this.#page}` }, ...this.#step(), ...pages[this.#page]());
    const title = box.querySelector("h1");
    if (title) title.tabIndex = -1;
    this.#root.replaceChildren(box);
    this.#updateTake();
  }

  #step(): HTMLElement[] {
    const hasModels = this.#copied ? this.#copied.models.length > 0 : this.#chosen.size > 0;
    const steps: Page[] = hasModels ? ["found", "compare", "places"] : ["found", "places"];
    const at = steps.indexOf(this.#page);
    return at < 0 ? [] : [element("p", { className: "welcome-step", textContent: this.#texts.step(at + 1, steps.length) })];
  }

  #button(textContent: string, action: () => void, className = ""): HTMLButtonElement {
    const node = element("button", { type: "button", textContent, className, disabled: this.#isBusy });
    node.addEventListener("click", action);
    return node;
  }

  #heading(title: string, text: string): HTMLElement[] {
    return [element("h1", { textContent: title }), element("p", { className: "lead", textContent: text })];
  }

  #newcomer(): HTMLElement[] {
    const t = this.#texts.newcomer;
    const card = (icon: string, title: string, hint: string, action: () => void) => {
      const node = this.#button("", action, "choice");
      node.innerHTML = `<svg viewBox="0 0 34 26" aria-hidden="true"><path d="${icon}"/></svg>`;
      node.append(element("span", {}, element("b", { textContent: title }), element("small", { textContent: hint })));
      return node;
    };
    const old = card(ICONS.old, t.old, t.oldHint, () => (this.#installed ? this.#take(this.#installed) : this.#go("locate")));
    old.id = "old-choice";
    this.#updateOldChoice(old);
    const picture = element("div", { className: "welcome-picture", ariaHidden: "true" });
    picture.innerHTML = `<svg viewBox="0 0 ${HERO.width} ${HERO.height}">${drawModel(solidOf(this.#hero), FROM_THE_SIDE, HERO)}</svg>`;
    return [
      picture,
      ...this.#heading(t.title, t.text),
      element(
        "div",
        { className: "choices" },
        card(ICONS.tour, t.tour, t.tourHint, this.#events.create),
        old,
        card(ICONS.sample, t.sample, t.sampleHint, this.#events.sample),
        card(ICONS.skip, t.skip, t.skipHint, this.#events.finish),
      ),
    ];
  }

  /** In place, because the user may be about to click. */
  #updateOldChoice(choice = this.#root.querySelector("#old-choice")): void {
    if (!choice || !this.#installed) return;
    choice.classList.add("is-found");
    choice.querySelector("small")!.textContent = this.#texts.newcomer.oldFound(this.#installed.models.length);
  }

  #locate(): HTMLElement[] {
    const { locate: t, back, found } = this.#texts;
    const choose = async () => {
      this.#setBusy(true);
      const old = await this.#events.choose().catch(() => null);
      const found = old && this.#withAirfoilSearch(old);
      if (found && isEmpty(found)) await found.search;
      this.#setBusy(false);
      if (!this.isOpen) return;
      if (!found) return this.#installed && this.#take(this.#installed);
      this.#searches++;
      this.#installed = undefined;
      this.#isSearching = false;
      if (!isEmpty(found)) return this.#take(found);
      this.#isNothingThere = true;
      this.#draw();
    };
    return [
      ...this.#heading(t.title, t.text),
      element("p", { className: "hint", textContent: this.#isSearching ? this.#texts.searching : isWindows() ? t.notFound : t.elsewhere }),
      element(
        "details",
        { className: "where" },
        element("summary", { textContent: t.where }),
        element("p", { className: "hint", textContent: t.tip }),
        element("h2", { textContent: t.models }),
        element("code", { textContent: OLD_MODEL_FOLDER }),
        element("h2", { textContent: t.airfoils }),
        element("code", { textContent: OLD_AIRFOIL_FOLDER }),
      ),
      ...(this.#isNothingThere ? [element("p", { className: "hint problem", role: "alert", textContent: t.nothing })] : []),
      element(
        "div",
        { className: "welcome-end" },
        this.#isLater ? this.#button(found.cancel, this.#events.finish) : this.#button(back, () => this.#go("newcomer")),
        this.#button(t.choose, () => void choose(), "primary"),
      ),
    ];
  }

  #found(): (HTMLElement | string)[] {
    const { found: t, back } = this.#texts;
    const { models, failed } = this.#old;
    const take = this.#button("", () => void this.#copy(), "primary");
    take.id = "take-old";
    const card = (old: OldModel) => {
      const box = element("input", { type: "checkbox", checked: this.#chosen.has(old), disabled: this.#isBusy });
      box.addEventListener("change", () => {
        if (box.checked) this.#chosen.add(old);
        else this.#chosen.delete(old);
        this.#updateTake();
      });
      const { format } = this.#events;
      const wingspanM = (2 * old.variant.wing.sections.at(-1)!.positionMm) / 1000;
      const node = element("label", { className: "old-model" });
      node.innerHTML = `<svg viewBox="0 0 ${PICTURE.width} ${PICTURE.height}" aria-hidden="true">${drawModel(solidOf(old.variant), FROM_THE_SIDE, PICTURE)}</svg>`;
      node.append(
        element("span", {}, box, element("b", { textContent: old.name })),
        element("small", { textContent: `${format(wingspanM, 2, 2)} m, ${t.variants(old.variantCount)}` }),
      );
      if (old.isPresent) node.append(element("small", { textContent: t.present }));
      if (old.missingAirfoils.length > 0) {
        node.append(element("small", { className: "problem", textContent: t.missing(old.missingAirfoils.join(", ")) }));
      }
      return node;
    };

    const skip = () => {
      if (this.#isLater) return this.#events.finish();
      this.#chosen.clear();
      this.#withAirfoils = false;
      this.#go("places");
    };
    const target = element("b", { textContent: this.#settings?.modelTarget ?? "" });
    return [
      ...this.#heading(this.#isLater ? t.titleLater : t.title, t.text(models.length)),
      element("div", { className: "old-models" }, ...models.map(card)),
      ...(failed.length > 0
        ? [element("p", { className: "hint problem", textContent: t.unreadable(failed.map(({ fileName }) => fileName).join(", ")) })]
        : []),
      element("div", { id: "old-airfoils" }, ...this.#airfoilChoice()),
      ...(models.length > 0
        ? [element("p", { className: "target" }, `${t.folder} `, target, " ", this.#button(t.change, this.#events.chooseTarget, "link"))]
        : []),
      element("p", { className: "hint", textContent: t.safe }),
      element(
        "div",
        { className: "welcome-end" },
        ...(this.#isInstalled && this.#isLater ? [] : [this.#button(back, () => this.#go(this.#isInstalled ? "newcomer" : "locate"))]),
        this.#button(this.#isLater ? t.cancel : t.skip, skip),
        take,
      ),
    ];
  }

  #airfoilChoice(): HTMLElement[] {
    const { found: t, ownVersion } = this.#texts;
    const { airfoils } = this.#old;
    if (airfoils?.length === 0) return [];
    const box = element("input", { type: "checkbox", checked: this.#withAirfoils, disabled: this.#isBusy });
    box.addEventListener("change", () => {
      this.#withAirfoils = box.checked;
      this.#updateTake();
    });
    const names = (airfoils ?? []).map(({ name, isChanged }) => (isChanged ? `${name} (${ownVersion})` : name));
    const rest = names.length - MAX_LISTED_AIRFOILS;
    const list = names.slice(0, MAX_LISTED_AIRFOILS).join(", ") + (rest > 0 ? ` +${rest}` : "");
    const [title, hint] = airfoils ? [t.airfoils(list), t.airfoilsHint] : [t.airfoilsSearch, t.airfoilsSearchHint];
    const text = element("span", {}, element("b", { textContent: title }), element("small", { textContent: hint }));
    return [element("label", { className: "mode" }, box, text)];
  }

  /** In place, because the user may be about to click. */
  #updateFound(): void {
    this.#root.querySelector("#old-airfoils")?.replaceChildren(...this.#airfoilChoice());
    this.#updateTake();
  }

  #updateTake(): void {
    const take = this.#root.querySelector<HTMLButtonElement>("#take-old");
    if (!take) return;
    const { found: t } = this.#texts;
    const hasAirfoils = this.#withAirfoils && (this.#old.airfoils?.length ?? 0) > 0;
    take.textContent = this.#isBusy ? t.copying : t.take(this.#chosen.size);
    take.disabled = this.#isBusy || (this.#chosen.size === 0 && !hasAirfoils);
    this.#root.querySelector(".welcome-step")?.replaceWith(...this.#step());
  }

  async #copy(): Promise<void> {
    const { models, search } = this.#old;
    this.#setBusy(true);
    if (this.#withAirfoils) await search;
    const positions = [...models.keys()].filter((index) => this.#chosen.has(models[index]!));
    const copied = await this.#events.copy(positions, this.#withAirfoils, this.#texts.ownVersion);
    this.#setBusy(false);
    if (!copied || !this.isOpen) return;
    const failed = new Set(copied.failedModels);
    this.#copied = { models: positions.filter((index) => !failed.has(index)).map((index) => models[index]!), airfoilCount: copied.airfoils.length };
    this.#isClassic = this.#settings?.calculationMode === "classic";
    this.#go(this.#copied.models.length > 0 ? "compare" : "places");
  }

  #setBusy(isBusy: boolean): void {
    this.#isBusy = isBusy;
    if (this.isOpen) this.#draw();
  }

  #compare(): HTMLElement[] {
    const { compare: t, next } = this.#texts;
    const { format } = this.#events;
    const number = (value: number | undefined, unit = "") => (value === undefined ? "–" : `${format(value, 1, 1)}${unit}`);
    const { models } = this.#copied!;
    const head = element(
      "thead",
      {},
      element("tr", {}, element("th", { rowSpan: 2, textContent: t.model }), element("th", { colSpan: 2, textContent: t.centerOfGravity }), element("th", { colSpan: 2, textContent: t.glide })),
      element("tr", {}, ...[t.before, t.now, t.before, t.now].map((textContent) => element("th", { textContent }))),
    );
    const rows = models.map(({ name, before, now }) => {
      const problem = now.problem ?? before.problem;
      const reason = problem && problemText(texts[this.#language], problem, (value) => format(value, 0));
      const figures = [before.safeCenterOfGravityMm, now.safeCenterOfGravityMm, before.bestGlideRatio, now.bestGlideRatio];
      if (figures.every((figure) => figure === undefined)) {
        const cell = element("td", { colSpan: 4, className: "problem", textContent: reason ?? texts[this.#language].warnings.other });
        return element("tr", {}, element("td", { textContent: name }), cell);
      }
      const cells = [
        name,
        number(before.safeCenterOfGravityMm, " mm"),
        number(now.safeCenterOfGravityMm, " mm"),
        number(before.bestGlideRatio),
        number(now.bestGlideRatio),
      ].map((textContent) => element("td", { textContent }));
      if (reason) cells[0]!.append(element("small", { className: "problem", textContent: reason }));
      return element("tr", { className: isNotable(before, now) ? "notable" : "" }, ...cells);
    });
    const notable = models.filter(({ before, now }) => isNotable(before, now)).map(({ name }) => name);
    const confirm = () => {
      this.#events.chooseMode(this.#isClassic);
      this.#go("places");
    };
    const choice = (isClassic: boolean, title: string, hint: string) => {
      const radio = element("input", { type: "radio", name: "mode", checked: this.#isClassic === isClassic });
      radio.addEventListener("change", () => (this.#isClassic = isClassic));
      return element("label", { className: "mode" }, radio, element("span", {}, element("b", { textContent: title }), element("small", { textContent: hint })));
    };
    return [
      ...this.#heading(t.title, t.text),
      element("div", { className: "compare-table" }, element("table", {}, head, element("tbody", {}, ...rows))),
      ...(notable.length > 0 ? [element("p", { className: "warning", textContent: t.notable(notable.join(", ")) })] : []),
      ...(models.some(({ now }) => now.problem) ? [element("p", { className: "hint", textContent: t.incomplete })] : []),
      element("div", { className: "modes" }, choice(false, t.modern, t.modernHint), choice(true, t.classic, t.classicHint)),
      element("p", { className: "hint", textContent: t.later }),
      element("div", { className: "welcome-end" }, this.#button(next, confirm, "primary")),
    ];
  }

  #places(): HTMLElement[] {
    const { places: t, back } = this.#texts;
    const list = element("dl", { className: "places-list" });
    for (const [before, now] of [[t.before, t.now], ...t.rows]) {
      list.append(element("dt", { textContent: before! }), element("dd", { textContent: now! }));
    }
    const copied = this.#copied;
    const title = copied ? t.copied(copied.models.length, copied.airfoilCount) : t.nothingCopied;
    const isAnything = !copied || copied.models.length + copied.airfoilCount > 0;
    const note = element("div", { className: "copied" }, element("b", { textContent: title }), element("small", { textContent: this.#isInstalled ? t.oldApp : t.originals }));
    return [
      ...this.#heading(t.title, t.text),
      ...(isAnything && (copied || this.#isInstalled) ? [note] : []),
      list,
      ...(this.#isInstalled ? [element("p", { className: "hint", textContent: t.howToStop })] : []),
      element(
        "div",
        { className: "welcome-end" },
        ...(copied ? [] : [this.#button(back, () => this.#take(this.#old))]),
        this.#button(t.done, this.#events.finish, "primary"),
      ),
    ];
  }
}

/** Without airfoils as long as Liftoff looks for them. */
function isEmpty({ models, failed, airfoils }: Found): boolean {
  return models.length + failed.length + (airfoils?.length ?? 0) === 0;
}

function isNotable(before: KeyFigures, now: KeyFigures): boolean {
  const [from, to] = [before.safeCenterOfGravityMm, now.safeCenterOfGravityMm];
  if (from === undefined || to === undefined) return from !== to;
  return Math.abs(from - to) >= NOTABLE_MM;
}
