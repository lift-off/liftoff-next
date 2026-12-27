import type { CopiedFiles, KeyFigures, OldLiftoff, OldModel, Settings } from "./backend.ts";
import { element } from "./dom.ts";
import { isWindows } from "./preferences.ts";
import type { Variant } from "./model.ts";
import { FROM_THE_SIDE, drawModel, solidOf } from "./solid.ts";
import type { Language } from "./texts.ts";
import { welcomeTexts } from "./welcometexts.ts";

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

type Page = "searching" | "newcomer" | "locate" | "found" | "compare" | "places";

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
  find(ownVersion: string): Promise<OldLiftoff | null>;
  choose(ownVersion: string): Promise<OldLiftoff | null>;
  /** `models` are positions in the list. `undefined` if nothing was copied. */
  copy(models: number[], withAirfoils: boolean, ownVersion: string): Promise<CopiedFiles | undefined>;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

/** Greets a new user and brings over the models of the old Liftoff. */
export class Welcome {
  readonly #root: HTMLElement;
  readonly #events: WelcomeEvents;
  readonly #hero: Variant;
  #language: Language = "de";
  #settings: Settings | undefined;
  #page: Page = "newcomer";
  /** The user asked for the import, so this is no greeting. */
  #isLater = false;
  /** The old Liftoff is on this computer. */
  #isInstalled = false;
  #old: OldLiftoff = { models: [], airfoils: [], failed: [] };
  #chosen = new Set<OldModel>();
  #withAirfoils = true;
  #copied: { models: OldModel[]; airfoilCount: number } | undefined;
  /** How the copied models calculate. */
  #isClassic = false;
  #isBusy = false;
  /** The chosen folder has no files of the old Liftoff. */
  #isNothingThere = false;

  constructor(root: HTMLElement, hero: Variant, events: WelcomeEvents) {
    this.#root = root;
    this.#hero = hero;
    this.#events = events;
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  update(language: Language, settings: Settings): void {
    this.#language = language;
    this.#settings = settings;
    if (this.isOpen) this.#draw();
  }

  /** `isLater` leaves out the greeting and starts with the import. */
  async open(isLater: boolean): Promise<void> {
    this.#isLater = isLater;
    this.#isInstalled = false;
    this.#copied = undefined;
    this.#root.hidden = false;
    this.#go("searching");
    const old = await this.#events.find(this.#texts.ownVersion).catch(() => null);
    if (!this.isOpen || this.#page !== "searching") return;
    this.#isInstalled = old !== null;
    if (old) this.#take(old);
    else this.#go(isLater ? "locate" : "newcomer");
  }

  close(): void {
    if (!this.isOpen) return;
    this.#root.hidden = true;
    this.#events.closed();
  }

  get #texts() {
    return welcomeTexts[this.#language];
  }

  #take(old: OldLiftoff): void {
    this.#old = old;
    this.#chosen = new Set(old.models.filter(({ isPresent }) => !isPresent));
    this.#withAirfoils = old.airfoils.length > 0;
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
      searching: () => [element("p", { className: "lead", textContent: this.#texts.searching })],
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
    const picture = element("div", { className: "welcome-picture", ariaHidden: "true" });
    picture.innerHTML = `<svg viewBox="0 0 ${HERO.width} ${HERO.height}">${drawModel(solidOf(this.#hero), FROM_THE_SIDE, HERO)}</svg>`;
    return [
      picture,
      ...this.#heading(t.title, t.text),
      element(
        "div",
        { className: "choices" },
        card(ICONS.tour, t.tour, t.tourHint, this.#events.create),
        card(ICONS.old, t.old, t.oldHint, () => this.#go("locate")),
        card(ICONS.sample, t.sample, t.sampleHint, this.#events.sample),
        card(ICONS.skip, t.skip, t.skipHint, this.#events.finish),
      ),
    ];
  }

  #locate(): HTMLElement[] {
    const { locate: t, back, found } = this.#texts;
    const choose = async () => {
      this.#setBusy(true);
      const old = await this.#events.choose(this.#texts.ownVersion).catch(() => null);
      this.#setBusy(false);
      if (!old || !this.isOpen) return;
      if (old.models.length + old.airfoils.length + old.failed.length > 0) return this.#take(old);
      this.#isNothingThere = true;
      this.#draw();
    };
    return [
      ...this.#heading(t.title, t.text),
      element("p", { className: "hint", textContent: isWindows() ? t.notFound : t.elsewhere }),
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
    const { found: t, back, ownVersion } = this.#texts;
    const { models, airfoils, failed } = this.#old;
    const take = this.#button("", () => void this.#copy(), "primary");
    const count = () => {
      take.textContent = this.#isBusy ? t.copying : t.take(this.#chosen.size);
      take.disabled = this.#isBusy || (this.#chosen.size === 0 && !this.#withAirfoils);
      this.#root.querySelector(".welcome-step")?.replaceWith(...this.#step());
    };
    count();

    const card = (old: OldModel) => {
      const box = element("input", { type: "checkbox", checked: this.#chosen.has(old), disabled: this.#isBusy });
      box.addEventListener("change", () => {
        if (box.checked) this.#chosen.add(old);
        else this.#chosen.delete(old);
        count();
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

    const airfoilChoice = () => {
      const box = element("input", { type: "checkbox", checked: this.#withAirfoils, disabled: this.#isBusy });
      box.addEventListener("change", () => {
        this.#withAirfoils = box.checked;
        count();
      });
      const names = airfoils.map(({ name, isChanged }) => (isChanged ? `${name} (${ownVersion})` : name));
      const rest = names.length - MAX_LISTED_AIRFOILS;
      const list = names.slice(0, MAX_LISTED_AIRFOILS).join(", ") + (rest > 0 ? ` +${rest}` : "");
      const text = element("span", {}, element("b", { textContent: t.airfoils(list) }), element("small", { textContent: t.airfoilsHint }));
      return element("label", { className: "mode" }, box, text);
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
      ...(airfoils.length > 0 ? [airfoilChoice()] : []),
      ...(models.length > 0
        ? [element("p", { className: "target" }, `${t.folder} `, target, " ", this.#button(t.change, this.#events.chooseTarget, "link"))]
        : []),
      element("p", { className: "hint", textContent: t.safe }),
      element(
        "div",
        { className: "welcome-end" },
        ...(this.#isInstalled ? [] : [this.#button(back, () => this.#go("locate"))]),
        this.#button(this.#isLater ? t.cancel : t.skip, skip),
        take,
      ),
    ];
  }

  async #copy(): Promise<void> {
    const { models } = this.#old;
    this.#setBusy(true);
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
      const cells = [
        name,
        number(before.safeCenterOfGravityMm, " mm"),
        number(now.safeCenterOfGravityMm, " mm"),
        number(before.bestGlideRatio),
        number(now.bestGlideRatio),
      ].map((textContent) => element("td", { textContent }));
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

function isNotable(before: KeyFigures, now: KeyFigures): boolean {
  const [from, to] = [before.safeCenterOfGravityMm, now.safeCenterOfGravityMm];
  if (from === undefined || to === undefined) return from !== to;
  return Math.abs(from - to) >= NOTABLE_MM;
}
