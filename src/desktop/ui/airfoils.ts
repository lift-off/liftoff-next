import { showAirfoilSources } from "./airfoilsources.ts";
import { airfoilDetails, computePolars, searchAirfoils } from "./backend.ts";
import type { AirfoilDetails, AirfoilHit, AirfoilSearch, PolarCurve } from "./backend.ts";
import { nearestPolarPoint, polarChart } from "./charts.ts";
import { element } from "./dom.ts";
import { helpButton, infoButton } from "./help.ts";
import type { Variant } from "./model.ts";
import { parseNumber } from "./texts.ts";
import type { Texts } from "./texts.ts";

export interface AirfoilPageState {
  /** `undefined` shows only the library. */
  model: AirfoilPageModel | undefined;
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

export interface AirfoilPageModel {
  id: number;
  name: string;
  variants: Variant[];
  place: AirfoilPlace;
}

/** Where the chosen airfoil goes. */
export interface AirfoilPlace {
  /** Name of the wing section. */
  section: string;
  chordMm: number;
  /** The airfoil of the section, if somebody has it. */
  current: string | undefined;
  /** Set if the choice replaces a missing airfoil everywhere in the model. */
  missing: string | undefined;
  canBlend: boolean;
  /** The choice counts for the whole wing. `section` is then the wing root. */
  isWholeWing: boolean;
}

export interface AirfoilPageEvents {
  /** `undefined` means blended between the neighbors. */
  choose(airfoil: string | undefined, place: AirfoilPlace): void;
  close(): void;
  importAirfoils(fromFolder: boolean): void;
  create(): void;
  /** Changes the airfoil, or a copy of it. */
  edit(name: string, isCopy: boolean): void;
  export(name: string): void;
  delete(name: string): void;
  polarsAdded(): void;
}

/** Leaves half of the processor for the rest. */
const PARALLEL_ANALYSES = Math.min(4, Math.max(1, Math.floor(navigator.hardwareConcurrency / 2)));

/** Reynolds numbers with a typical use, see `Texts.reynoldsUses`. */
const REYNOLDS_USES = [60_000, 100_000, 200_000, 400_000];

/** For the speeds, as long as no wing section gives the chord. */
const USUAL_CHORD_MM = 200;

/** Search, outline and polars of the airfoils. */
export class AirfoilPage {
  readonly #root: HTMLElement;
  readonly #events: AirfoilPageEvents;
  readonly #input = element("input", { type: "search", autocomplete: "off", spellcheck: false });
  readonly #list = element("div", { className: "airfoil-list" });
  readonly #count = element("p", { className: "note" });
  readonly #toolbar = element("header", { className: "toolbar" });
  readonly #detail = element("div", { className: "airfoil-detail" });
  readonly #minThickness = element("input", { type: "text", inputMode: "decimal", autocomplete: "off" });
  readonly #maxThickness = element("input", { type: "text", inputMode: "decimal", autocomplete: "off" });
  readonly #thickness = element("div", { className: "thickness" });
  readonly #imports = element("div", { className: "buttons" });
  readonly #sources = element("button", { type: "button", className: "link more-airfoils" });
  readonly #progress = element("div", { className: "progress", role: "status", hidden: true });
  /** Airfoils that wait for their polars. */
  #waiting: string[] = [];
  #running = 0;
  #computed = 0;
  #total = 0;
  /** The analysis gave no useful result. */
  readonly #failed = new Set<string>();
  #state: AirfoilPageState | undefined;
  #found: AirfoilSearch | undefined;
  #selected: string | undefined;
  #details: AirfoilDetails | undefined;
  #current: AirfoilDetails | undefined;
  #reynolds = REYNOLDS_USES[1]!;
  /** Only the answer to the last question counts. */
  #searches = 0;
  #loads = 0;

  constructor(root: HTMLElement, events: AirfoilPageEvents) {
    this.#root = root;
    this.#events = events;
    this.#toolbar.dataset["tauriDragRegion"] = "";
    const side = element("div", { className: "airfoil-search" }, this.#input, this.#thickness, this.#count, this.#list, this.#progress, this.#sources, this.#imports);
    root.append(this.#toolbar, element("div", { className: "workspace" }, side, this.#detail));
    for (const input of [this.#input, this.#minThickness, this.#maxThickness]) {
      input.addEventListener("input", () => void this.#search(false));
    }
    this.#sources.addEventListener("click", () => showAirfoilSources(this.#state!.t, () => this.#events.importAirfoils(false)));
    root.addEventListener("keydown", (e) => this.#onKey(e));
  }

  get isOpen(): boolean {
    return !this.#root.hidden;
  }

  /** Open without a model. */
  get isLibrary(): boolean {
    return this.isOpen && !this.#state?.model;
  }

  get #place(): AirfoilPlace | undefined {
    return this.#state!.model?.place;
  }

  get #chordMm(): number {
    return this.#place?.chordMm ?? USUAL_CHORD_MM;
  }

  open(state: AirfoilPageState): void {
    this.#state = state;
    this.#root.hidden = false;
    this.#input.value = state.model?.place.missing ?? "";
    this.#selected = state.model?.place.current;
    this.#details = undefined;
    this.#current = undefined;
    this.#found = undefined;
    this.#render();
    this.#input.focus();
    void this.#search(true);
    void this.#loadCurrent();
    void this.#load();
  }

  close(): void {
    this.#root.hidden = true;
  }

  /** Shows an airfoil that is new in the library. */
  showNew(name: string): void {
    for (const input of [this.#input, this.#minThickness, this.#maxThickness]) input.value = "";
    this.#selected = undefined;
    this.#select(name);
    void this.#search(true);
  }

  /** After a change of the library. */
  async reload(): Promise<void> {
    void this.#loadCurrent();
    await this.#load();
    // A deleted airfoil makes room for the first one of the list.
    if (!this.#details) this.#selected = undefined;
    void this.#search(true);
  }

  /** Computes missing polars in the background, some at a time. */
  computePolars(names: string[]): void {
    if (this.#running === 0) this.#computed = 0;
    this.#waiting.push(...names.filter((name) => !this.#waiting.includes(name)));
    this.#total = this.#computed + this.#running + this.#waiting.length;
    while (this.#running < PARALLEL_ANALYSES && this.#waiting.length > 0) void this.#computeNext();
    this.#renderProgress();
  }

  async #computeNext(): Promise<void> {
    this.#running++;
    for (let name = this.#waiting.shift(); name !== undefined; name = this.#waiting.shift()) {
      const isUseful = await computePolars(this.#state!.model?.id, name).catch(() => false);
      this.#computed++;
      if (!isUseful) this.#failed.add(name);
      this.#renderProgress();
      if (name === this.#selected) void this.#load();
      if (isUseful) this.#events.polarsAdded();
    }
    this.#running--;
    this.#renderProgress();
  }

  #renderProgress(): void {
    const { t } = this.#state!;
    this.#progress.hidden = this.#running === 0;
    const stop = element("button", { type: "button", textContent: t.stop });
    stop.addEventListener("click", () => {
      this.#waiting = [];
      this.#total = this.#computed + this.#running;
      this.#renderProgress();
    });
    this.#progress.replaceChildren(element("span", { textContent: t.analyzing(Math.min(this.#computed + 1, this.#total), this.#total) }), stop);
  }

  /** Shows the same page in another language. */
  translate(t: Texts, section: string): void {
    if (!this.#state || !this.isOpen) return;
    const { model } = this.#state;
    const place = model && { ...model.place, section: model.place.isWholeWing ? t.root : section };
    this.#state = { ...this.#state, t, model: model && { ...model, place: place! } };
    this.#render();
  }

  #render(): void {
    this.#input.placeholder = this.#state!.t.searchAirfoils;
    this.#input.ariaLabel = this.#state!.t.searchAirfoils;
    this.#renderToolbar();
    this.#renderSearch();
    this.#renderProgress();
    this.#renderList();
    this.#renderDetail();
  }

  #renderSearch(): void {
    const { t } = this.#state!;
    this.#minThickness.ariaLabel = t.minThickness;
    this.#maxThickness.ariaLabel = t.maxThickness;
    this.#thickness.replaceChildren(t.thicknessFrom, this.#minThickness, t.thicknessTo, this.#maxThickness, "%");
    this.#sources.textContent = t.airfoilSources.open;
    const button = (textContent: string, title: string, fromFolder: boolean) => {
      const node = element("button", { type: "button", textContent, title });
      node.addEventListener("click", () => this.#events.importAirfoils(fromFolder));
      return node;
    };
    const create = element("button", { type: "button", textContent: t.airfoilEditor.new, title: t.airfoilEditor.newHint });
    create.addEventListener("click", () => this.#events.create());
    this.#imports.replaceChildren(create, button(t.importFiles, t.importFilesHint, false), button(t.importFolder, t.importFolderHint, true));
  }

  async #search(keepsSelection: boolean): Promise<void> {
    const { model } = this.#state!;
    const search = ++this.#searches;
    const found = await searchAirfoils(model?.id, model?.variants ?? [], this.#input.value, {
      minPercent: parseNumber(this.#minThickness.value),
      maxPercent: parseNumber(this.#maxThickness.value),
    });
    if (search !== this.#searches || !found) return;
    this.#found = found;
    this.#list.scrollTop = 0;
    this.#renderList();
    if (!(keepsSelection && this.#selected !== undefined)) this.#select(found.hits[0]?.name);
  }

  #select(name: string | undefined): void {
    if (name === this.#selected) return;
    this.#selected = name;
    this.#markSelected();
    void this.#load();
  }

  async #load(): Promise<void> {
    const load = ++this.#loads;
    const name = this.#selected;
    const details = name === undefined ? null : await airfoilDetails(this.#state!.model?.id, name, this.#chordMm);
    if (load !== this.#loads) return;
    this.#details = details ?? undefined;
    this.#renderToolbar();
    this.#renderDetail();
  }

  async #loadCurrent(): Promise<void> {
    const { model } = this.#state!;
    if (model?.place.current === undefined) return;
    const { current, chordMm } = model.place;
    const details = await airfoilDetails(model.id, current, chordMm);
    if (model.id !== this.#state!.model?.id || current !== this.#place?.current) return;
    this.#current = details ?? undefined;
    this.#renderDetail();
  }

  #onKey(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.preventDefault();
      this.#events.close();
    }
    if (e.target !== this.#input) return;
    if (e.key === "Enter") this.#choose();
    const direction = { ArrowUp: -1, ArrowDown: 1 }[e.key];
    const hits = this.#found?.hits;
    if (!direction || !hits?.length) return;
    e.preventDefault();
    const index = hits.findIndex(({ name }) => name === this.#selected);
    const next = Math.min(hits.length - 1, Math.max(0, index + direction));
    this.#select(hits[next]!.name);
    this.#list.children[next]?.scrollIntoView({ block: "nearest" });
  }

  get #canChoose(): boolean {
    return this.#place !== undefined && this.#details !== undefined && this.#details.name !== this.#place.current;
  }

  #choose(): void {
    if (this.#canChoose) this.#events.choose(this.#details!.name, this.#place!);
  }

  #renderToolbar(): void {
    const { t, model } = this.#state!;
    const title = element("h1", { textContent: t.airfoils });
    title.dataset["tauriDragRegion"] = "";
    if (!model) {
      this.#toolbar.replaceChildren(title, element("span", { className: "spacer" }), helpButton(t, "airfoils"));
      return;
    }
    const { place } = model;
    const button = (textContent: string, action: () => void) => {
      const node = element("button", { type: "button", textContent });
      node.addEventListener("click", action);
      return node;
    };
    const useLabel =
      place.missing !== undefined ? t.replaceAirfoil(place.missing) : place.isWholeWing ? t.useAirfoilForWing : t.useAirfoil(place.section);
    const choose = button(useLabel, () => this.#choose());
    choose.classList.add("primary");
    choose.disabled = !this.#canChoose;
    const blend = button(t.blendedAirfoil, () => this.#events.choose(undefined, place));
    blend.title = t.blendHint;
    blend.hidden = !place.canBlend || place.missing !== undefined;
    const back = button(t.backTo(model.name), () => this.#events.close());
    back.classList.add("back");
    this.#toolbar.replaceChildren(
      title,
      element("span", { className: "spacer" }),
      blend,
      choose,
      back,
      helpButton(t, "airfoils"),
    );
  }

  #renderList(): void {
    const { t, format } = this.#state!;
    const found = this.#found;
    if (!found) return;
    const { hits, total, isSimilar } = found;
    this.#count.textContent =
      total === 0 ? t.noAirfoil : isSimilar ? t.similarAirfoils : total > hits.length ? t.firstAirfoils(hits.length, total) : t.airfoilCount(total);
    this.#list.replaceChildren(
      ...hits.map((hit) => {
        const notes = [
          hit.thicknessPercent === undefined ? "" : t.thickness(format(hit.thicknessPercent, 1, 1)),
          hit.isInModel ? t.inModel : "",
          hit.isOwn ? t.ownAirfoil : "",
        ].filter(Boolean);
        const text = element("span", {}, element("b", { textContent: hit.name }), element("small", { textContent: notes.join(", ") }));
        if (hit.outlineUnclear) text.append(element("small", { className: "problem", textContent: t.checkOutline }));
        const button = element("button", { type: "button" });
        button.innerHTML = thumbnail(hit);
        button.append(text);
        button.addEventListener("click", () => this.#select(hit.name));
        return button;
      }),
    );
    this.#markSelected();
  }

  #markSelected(): void {
    this.#found?.hits.forEach(({ name }, i) => {
      this.#list.children[i]!.ariaPressed = String(name === this.#selected);
    });
  }

  #renderDetail(): void {
    const details = this.#details;
    this.#detail.hidden = !details;
    if (!details) return;
    const { t, format } = this.#state!;
    const compared = this.#current?.name === details.name ? undefined : this.#current;

    const facts = [
      details.thicknessPercent === undefined ? "" : t.thickness(format(details.thicknessPercent, 1, 1)),
      details.camberPercent === undefined ? "" : t.camber(format(details.camberPercent, 1, 1)),
    ].filter(Boolean);
    const title = element("div", { className: "airfoil-title" }, element("h2", { textContent: details.name }), element("span", { textContent: facts.join(", ") }));
    if (compared) title.append(element("span", { className: "compared", textContent: t.compared(this.#place!.section, compared.name) }));

    const drawing = element("div", { className: "airfoil-outline" });
    drawing.innerHTML = outlineDrawing(details, compared);
    drawing.firstElementChild!.ariaLabel = t.outline;

    const problems = [
      details.outlineUnclear ? t.outlineUnclear : "",
      details.isUnusable ? t.unusableAirfoil : "",
      details.polars.length === 0 ? (this.#failed.has(details.name) ? t.analysisFailed : t.noPolarsOfAirfoil) : "",
    ].filter(Boolean);
    const warnings = problems.map((textContent) => element("p", { className: "problem", textContent }));
    const methods = [...new Set(details.polars.map(({ method }) => method))].filter((method) => method !== undefined);
    const origin = [details.description, details.source, ...methods.map((method) => t.computedWith(method))].filter((text) => text !== undefined);
    const notes = origin.map((textContent) => element("p", { className: "note", textContent }));

    this.#detail.replaceChildren(
      title,
      this.#tools(details),
      ...warnings,
      drawing,
      ...(details.polars.length > 0 ? [this.#polars(details, compared)] : this.#analysisButton(details)),
      ...notes,
    );
  }

  #tools({ name, isOwn }: AirfoilDetails): HTMLElement {
    const { airfoilEditor: texts } = this.#state!.t;
    const button = (textContent: string, title: string, action: () => void) => {
      const node = element("button", { type: "button", textContent, title });
      node.addEventListener("click", action);
      return node;
    };
    const buttons = [
      button(texts.edit, "", () => this.#events.edit(name, false)),
      button(texts.copy, texts.copyHint, () => this.#events.edit(name, true)),
      button(texts.export, texts.exportHint, () => this.#events.export(name)),
    ];
    if (isOwn) buttons.push(button(texts.deleteAirfoil, "", () => this.#events.delete(name)));
    return element("div", { className: "tools" }, ...buttons);
  }

  #analysisButton({ name }: AirfoilDetails): HTMLElement[] {
    if (this.#failed.has(name)) return [];
    const button = element("button", { type: "button", textContent: this.#state!.t.computePolars });
    button.addEventListener("click", () => {
      button.disabled = true;
      this.computePolars([name]);
    });
    return [button];
  }

  #polars(details: AirfoilDetails, compared: AirfoilDetails | undefined): HTMLElement {
    const { t, format } = this.#state!;
    const uses = REYNOLDS_USES.map((reynolds, i) => ({ polar: closest(details.polars, reynolds), use: t.reynoldsUses[i]! }));
    const rows = uses.filter(({ polar }, i) => uses.findIndex((other) => other.polar === polar) === i);
    const selected = closest(rows.map(({ polar }) => polar), this.#reynolds);
    const options = {
      selected: selected.points,
      others: rows.filter(({ polar }) => polar !== selected).map(({ polar }) => polar.points),
      compared: compared && compared.polars.length > 0 ? closest(compared.polars, selected.reynolds).points : undefined,
    };

    const chart = element("div", { className: "polar-chart" });
    const draw = (hovered?: number) => {
      const point = hovered === undefined ? undefined : selected.points[hovered];
      const label = point && t.polarPoint(format(point[0], 2, 2), format(point[1], 4, 4));
      chart.innerHTML = polarChart({ ...options, hovered, label, axes: t.polarAxes, format });
      chart.firstElementChild!.ariaLabel = t.polarChart;
    };
    draw();
    chart.addEventListener("pointermove", (e) => {
      const box = chart.getBoundingClientRect();
      draw(nearestPolarPoint(options, (e.clientX - box.left) / box.width, (e.clientY - box.top) / box.height));
    });
    chart.addEventListener("pointerleave", () => draw());

    const thousands = (reynolds: number) => `${format(reynolds / 1000, 0)}\u202f000`;
    const legend = element("p", { className: "legend" }, element("span", { className: "selected", textContent: details.name }));
    if (options.compared) legend.append(element("span", { className: "compared", textContent: compared!.name }));
    if (options.others.length > 0) legend.append(element("span", { textContent: t.otherReynolds }));

    const table = element("div", { className: "reynolds", role: "group", ariaLabel: t.terms.reynoldsNumber[0]! });
    table.append(
      element("div", {}, element("span", {}, "Re", infoButton(t, "reynoldsNumber")), element("span", { textContent: t.typicalFor }), element("span", { textContent: t.speedAtChord(format(this.#chordMm, 0)) })),
      ...rows.map(({ polar, use }) => {
        const button = element(
          "button",
          { type: "button", ariaPressed: String(polar === selected) },
          element("b", { textContent: thousands(polar.reynolds) }),
          element("span", {}, use, ...(polar.isUnreliable ? [element("small", { className: "problem", textContent: t.unreliable })] : [])),
          element("span", { textContent: `${format(polar.speedMPerS, 1, 1)} m/s` }),
        );
        button.addEventListener("click", () => {
          this.#reynolds = polar.reynolds;
          this.#renderDetail();
        });
        return button;
      }),
    );
    return element(
      "div",
      { className: "polars" },
      element("div", {}, element("h3", { textContent: t.polarAt(thousands(selected.reynolds)) }), legend, ...(selected.isUnreliable ? [element("p", { className: "problem", textContent: t.unreliablePolar })] : []), chart),
      element("div", {}, element("h3", { textContent: t.whichReynolds }), table, element("p", { className: "note", textContent: this.#place ? t.reynoldsNote(this.#place.section) : t.usualReynoldsNote(format(USUAL_CHORD_MM, 0)) })),
    );
  }
}

function closest(polars: PolarCurve[], reynolds: number): PolarCurve {
  const distance = (polar: PolarCurve) => Math.abs(Math.log(polar.reynolds / reynolds));
  return polars.reduce((best, polar) => (distance(polar) < distance(best) ? polar : best));
}

const scaled = (points: [number, number][]) => points.map(([x, y]) => [x * 100, -y * 100] as const);

const path = (points: (readonly [number, number])[]) => `M${points.map(([x, y]) => `${x.toFixed(2)} ${y.toFixed(2)}`).join("L")}`;

function thumbnail({ outline }: AirfoilHit): string {
  return `<svg viewBox="-1 -14 102 24" aria-hidden="true"><path d="${path(scaled(outline))}"/></svg>`;
}

function outlineDrawing({ outline }: AirfoilDetails, compared: AirfoilDetails | undefined): string {
  const points = scaled(outline);
  const others = compared ? scaled(compared.outline) : [];
  const heights = [...points, ...others].map(([, y]) => y);
  const top = Math.min(-8, ...heights) - 2;
  const height = Math.max(4, ...heights) + 2 - top;
  const dots = points.map(([x, y]) => `M${x.toFixed(2)} ${y.toFixed(2)}h0`).join("");
  return `<svg viewBox="-2 ${top} 104 ${height}" role="img">
    <path class="quarter" d="M-2 0H102"/><path class="surface" d="${path(points)}"/>
    ${others.length > 0 ? `<path class="compared" d="${path(others)}"/>` : ""}<path class="dots" d="${dots}"/>
  </svg>`;
}
