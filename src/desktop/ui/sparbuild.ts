import type { CapBuild, RovingBuild, SparStation } from "./backend.ts";
import { element } from "./dom.ts";
import { helpButton } from "./help.ts";
import { laidMm, withConfirmedCuts, withLaidRoving, withoutLastRoving, withoutRoving } from "./model.ts";
import type { Variant } from "./model.ts";
import type { Texts } from "./texts.ts";

export interface SparBuildState {
  variant: Variant;
  stations: SparStation[];
  build: RovingBuild;
  /** The laid rovings are not in a file yet. */
  isUnsaved: boolean;
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

export interface SparBuildEvents {
  change(variant: Variant): void;
  save(): void;
  close(): void;
}

/** More dots than this are hard to count. */
const MAX_DOTS = 12;

export function laidInAllCaps({ caps }: RovingBuild): number {
  return caps.reduce((sum, cap) => sum + cap.laidCount, 0);
}

/** How many rovings of this cut may still be laid. Results can be one step behind quick taps. */
export function missingRovings(build: RovingBuild, cap: CapBuild, cut: number, variant: Variant): number {
  const known = cap.laidMm.flat().length + cap.unusedMm.length;
  const { lengthMm, count } = build.cuts[cut]!;
  const pending = laidMm(variant, cap.cap).slice(known).filter((mm) => mm === lengthMm);
  return count - cap.laidMm[cut]!.length - pending.length;
}

/** To check off the rovings while the user lays them. */
export class SparBuildPage {
  readonly #root: HTMLElement;
  readonly #events: SparBuildEvents;
  readonly #toolbar = element("header", { className: "toolbar" });
  readonly #content = element("div", { className: "spar-build" });
  #state: SparBuildState | undefined;
  #cap = 0;
  /** Chosen by the user. Otherwise it is the longest one that is missing. */
  #cut: number | undefined;

  constructor(root: HTMLElement, events: SparBuildEvents) {
    this.#root = root;
    this.#events = events;
    this.#toolbar.dataset["tauriDragRegion"] = "";
    root.append(this.#toolbar, this.#content);
    document.addEventListener("keydown", (e) => this.#keyDown(e));
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  open(state: SparBuildState): void {
    this.#root.hidden = false;
    this.#cut = undefined;
    const firstMissing = state.build.caps.findIndex((cap) => cap.laidCount < state.build.countPerCap);
    this.#cap = Math.max(0, firstMissing);
    this.update(state);
    this.#focus("lay");
  }

  close(): void {
    this.#root.hidden = true;
  }

  update(state: SparBuildState): void {
    this.#state = state;
    const focused = this.#root.contains(document.activeElement) ? (document.activeElement as HTMLElement).dataset["key"] : undefined;
    const { t, build } = state;
    const texts = t.sparBuild;
    if (this.#cut !== undefined && this.#missing(this.#cut) <= 0) this.#cut = undefined;

    const back = this.#button("back", t.backTo(t.viewNames.spar), () => this.#events.close());
    const title = element("h1", { textContent: texts.title });
    title.dataset["tauriDragRegion"] = "";
    const save = this.#button("save", t.save, () => this.#events.save());
    const unsaved = state.isUnsaved ? [element("small", { textContent: texts.notSaved }), save] : [];
    this.#toolbar.replaceChildren(title, element("span", { className: "spacer" }), ...unsaved, back, helpButton(t, "spar#build"));

    this.#content.replaceChildren(
      ...(build.isChanged ? [this.#changed()] : []),
      this.#caps(),
      element("div", { className: "build-columns" }, element("div", {}, this.#next(), this.#chart()), this.#cuts()),
    );
    if (focused !== undefined) this.#focus(focused);
  }

  get #shownCap(): CapBuild {
    return this.#state!.build.caps[this.#cap]!;
  }

  /** `undefined` if the cap is complete. */
  get #shownCut(): number | undefined {
    if (this.#cut !== undefined) return this.#cut;
    const next = this.#state!.build.cuts.findIndex((_, cut) => this.#missing(cut) > 0);
    return next < 0 ? undefined : next;
  }

  #missing(cut: number): number {
    const { build, variant } = this.#state!;
    return cut < build.cuts.length ? missingRovings(build, this.#shownCap, cut, variant) : 0;
  }

  #focus(key: string): void {
    const target = this.#root.querySelector<HTMLElement>(`[data-key="${key}"]:not(:disabled)`) ?? this.#root.querySelector<HTMLElement>('[data-key^="cap"][aria-pressed="true"]');
    target?.focus({ preventScroll: true });
  }

  #button(key: string, textContent: string, action: () => void): HTMLButtonElement {
    const button = element("button", { type: "button", textContent });
    button.dataset["key"] = key;
    button.addEventListener("click", action);
    return button;
  }

  #lay(cut: number | undefined): void {
    if (cut === undefined || this.#missing(cut) <= 0) return;
    const { variant, build } = this.#state!;
    this.#cut = cut;
    this.#events.change(withLaidRoving(variant, build.cuts, this.#shownCap.cap, build.cuts[cut]!.lengthMm));
  }

  #takeBack(): void {
    this.#cut = undefined;
    this.#events.change(withoutLastRoving(this.#state!.variant, this.#shownCap.cap));
  }

  #showCap(index: number): void {
    this.#cap = index;
    this.#cut = undefined;
    this.update(this.#state!);
  }

  #keyDown(e: KeyboardEvent): void {
    // WebKit does not focus a clicked button, so the body gets the keys after a click.
    const isUnfocused = e.target === document.body;
    const isHere = isUnfocused || this.#root.contains(e.target as Node);
    if (!this.isOpen || !isHere || document.querySelector("dialog[open]") || e.altKey || e.ctrlKey || e.metaKey) return;
    const { build } = this.#state!;
    // A key that is held down must not lay one roving after the other.
    if (e.key === "Enter" && e.repeat) e.preventDefault();
    if (isUnfocused && (e.key === "Enter" || e.key === " ")) {
      e.preventDefault();
      if (!e.repeat) this.#lay(this.#shownCut);
      this.#focus("lay");
    }
    if (e.key === "Escape") this.#events.close();
    if (e.key === "Backspace" && !e.repeat) this.#takeBack();
    const toCap = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (toCap) {
      this.#showCap((this.#cap + toCap + build.caps.length) % build.caps.length);
      this.#focus("lay");
    }
    const toCut = { ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (toCut) {
      let cut = this.#shownCut ?? -1;
      do cut += toCut;
      while (cut >= 0 && cut < build.cuts.length && this.#missing(cut) <= 0);
      if (this.#shownCut !== undefined && cut >= 0 && cut < build.cuts.length) this.#cut = cut;
      this.update(this.#state!);
      this.#focus("lay");
      this.#root.querySelector(".cut-list .selected")?.scrollIntoView({ block: "nearest" });
    }
    if (toCap || toCut) e.preventDefault();
  }

  #changed(): HTMLElement {
    const { t, variant, build } = this.#state!;
    const unused = build.caps.reduce((sum, cap) => sum + cap.unusedMm.length, 0);
    const text = [t.sparBuild.changed, ...(unused > 0 ? [t.sparBuild.unused(unused)] : [])].join(" ");
    const confirm = this.#button("confirm", t.sparBuild.confirm, () => this.#events.change(withConfirmedCuts(variant, build.cuts)));
    return element("div", { className: "build-warning", role: "alert" }, element("p", { textContent: text }), confirm);
  }

  #caps(): HTMLElement {
    const { t, build } = this.#state!;
    const buttons = build.caps.map(({ cap, laidCount }, i) => {
      const button = this.#button(`cap${i}`, "", () => this.#showCap(i));
      const isComplete = laidCount >= build.countPerCap;
      button.ariaPressed = String(i === this.#cap);
      button.classList.toggle("complete", isComplete);
      const bar = element("i");
      bar.style.width = `${(laidCount / build.countPerCap) * 100}%`;
      button.append(
        element("span", { textContent: t.sparBuild.caps[cap] }),
        element("b", { textContent: isComplete ? t.sparBuild.complete : t.sparBuild.laidOf(laidCount, build.countPerCap) }),
        element("span", { className: "build-progress" }, bar),
      );
      return button;
    });
    return element("div", { className: "build-caps", role: "group", ariaLabel: t.sparBuild.cap }, ...buttons);
  }

  /** The large button, to hit with sticky fingers. */
  #next(): HTMLElement {
    const { t, format, build, variant } = this.#state!;
    const texts = t.sparBuild;
    const cut = this.#shownCut;
    const missing = build.countPerCap - this.#shownCap.laidCount;
    const lay = this.#button("lay", "", () => this.#lay(cut));
    lay.className = "primary";
    lay.disabled = cut === undefined;
    if (cut === undefined) lay.append(element("b", { textContent: texts.capComplete }));
    else lay.append(element("small", { textContent: texts.next }), element("b", { textContent: `${format(build.cuts[cut]!.lengthMm, 0)} mm` }), element("span", { textContent: texts.lay }));
    const takeBack = this.#button("take-back", texts.takeBack, () => this.#takeBack());
    takeBack.disabled = laidMm(variant, this.#shownCap.cap).length === 0;
    return element(
      "div",
      { className: "build-next" },
      lay,
      element("div", {}, element("span", { textContent: missing > 0 ? texts.missing(missing) : "", role: "status" }), takeBack),
      element("small", { className: "keys", textContent: texts.keys }),
    );
  }

  /** What each station needs, filled as far as it is laid. */
  #chart(): HTMLElement {
    const { t, format, stations } = this.#state!;
    const laid = this.#shownCap.laidAtStations;
    const highest = Math.max(...stations.map((s) => s.rovingCount)) || 1;
    const labelEvery = Math.ceil(stations.length / 12);
    const bars = stations.map((s, i) => {
      const filled = element("i");
      filled.style.height = `${(laid[i]! / highest) * 100}%`;
      const needed = element("i", { className: "needed" });
      needed.style.height = `${(s.rovingCount / highest) * 100}%`;
      return element(
        "div",
        { ariaLabel: `${format(s.positionMm, 0)} mm: ${t.sparBuild.laidOf(laid[i]!, s.rovingCount)}`, role: "img" },
        element("b", { textContent: String(s.rovingCount) }),
        element("span", {}, needed, filled),
        element("small", { textContent: i % labelEvery === 0 ? format(s.positionMm, 0) : "" }),
      );
    });
    return element("div", {}, element("h3", { textContent: t.rovingsPerCap }), element("div", { className: "bars" }, ...bars));
  }

  #cuts(): HTMLElement {
    const { t, format, variant, build } = this.#state!;
    const texts = t.sparBuild;
    const { cap, laidMm: laid } = this.#shownCap;
    const rows = build.cuts.map(({ lengthMm, count }, i) => {
      const lengths = laid[i]!;
      const length = `${format(lengthMm, 0)} mm`;
      const progress = texts.laidOf(lengths.length, count);
      const lay = this.#button(`cut${i}`, "", () => this.#lay(i));
      lay.ariaLabel = `${length}: ${progress}`;
      const dots = Array.from({ length: count <= MAX_DOTS ? count : 0 }, (_, n) => element("i", { className: n < lengths.length ? "laid" : "" }));
      lay.append(element("b", { textContent: length }), element("span", { className: "dots" }, ...dots), element("span", { textContent: progress }));
      const takeBack = this.#button(`back${i}`, "−", () => {
        this.#cut = i;
        this.#events.change(withoutRoving(variant, cap, lengths.at(-1)!));
      });
      takeBack.ariaLabel = takeBack.title = texts.takeBackLength(length);
      takeBack.disabled = lengths.length === 0;
      const row = element("li", {}, lay, takeBack);
      row.classList.toggle("complete", lengths.length >= count);
      row.classList.toggle("selected", i === this.#shownCut);
      return row;
    });
    const capCount = build.caps.length;
    const meters = (capCount * build.cuts.reduce((sum, { lengthMm, count }) => sum + lengthMm * count, 0)) / 1000;
    return element(
      "div",
      {},
      element("h3", { textContent: texts.cutList }),
      element("p", { className: "note", textContent: texts.total(build.countPerCap * capCount, format(meters, 1)) }),
      element("ol", { className: "cut-list" }, ...rows),
      element("p", { className: "note", textContent: texts.cutNote }),
    );
  }
}
