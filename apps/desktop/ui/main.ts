import { designModel, insertPanelBreak, onMenu, sampleModels, setMenu } from "./backend.ts";
import type { DesignResult } from "./backend.ts";
import { ModelDocument } from "./document.ts";
import { byId, element, infoButton } from "./dom.ts";
import { Drawing } from "./drawing.ts";
import { Inspector } from "./inspector.ts";
import { centerOfWidestPanelMm, isPanelBreak, withSections, withoutPanelBreak } from "./model.ts";
import type { Selection, Surface, Variant } from "./model.ts";
import { texts } from "./texts.ts";
import type { Language, Term } from "./texts.ts";

const RESULTS: [term: Term & keyof DesignResult, unit: string, decimals: number, provisional: boolean][] = [
  ["centerOfGravityMm", "mm", 0, true],
  ["neutralPointMm", "mm", 0, true],
  ["massG", "g", 0, false],
  ["areaDm2", "dm²", 1, false],
  ["aspectRatio", "", 1, false],
  ["meanAerodynamicChordMm", "mm", 0, false],
];

const documents = (await sampleModels()).map(({ name, variant }) => new ModelDocument(name, variant));
let current = documents[0]!;
let result: DesignResult | undefined;
let language = (localStorage.getItem("language") ?? (navigator.language.startsWith("de") ? "de" : "en")) as Language;
let resultCells: HTMLElement[] = [];

const events = { select, change };
const drawing = new Drawing(byId<SVGSVGElement>("drawing"), { ...events, insertBreak });
const inspector = new Inspector(byId("inspector"), {
  ...events,
  insertBreak: () => insertBreakInWidestPanel(),
  deleteBreak: () => deleteBreak(),
});

function format(value: number, decimals = 1, minDecimals = 0): string {
  const locale = navigator.language.startsWith(language) ? navigator.language : language;
  return value.toLocaleString(locale, {
    minimumFractionDigits: minDecimals,
    maximumFractionDigits: decimals,
    useGrouping: false,
  });
}

function render(): void {
  const { variant, selection } = current;
  const state = { variant, selection, result, t: texts[language], format };
  drawing.update(state);
  inspector.update(state);
  byId("title").textContent = current.name;
  byId<HTMLButtonElement>("undo").disabled = !current.canUndo;
  byId<HTMLButtonElement>("redo").disabled = !current.canRedo;
  for (const [i, [term, unit, decimals]] of RESULTS.entries()) {
    resultCells[i]!.textContent = result ? `${format(result[term], decimals, decimals)} ${unit}` : "–";
  }
}

let calculating = false;
let stale = false;

/** Asks for new results. While one request runs, later changes wait and only the last one counts. */
async function calculate(): Promise<void> {
  stale = true;
  if (calculating) return;
  calculating = true;
  while (stale) {
    stale = false;
    result = await designModel(current.variant).catch((error: unknown) => {
      console.error("designModel failed", error);
      return undefined;
    });
  }
  calculating = false;
  render();
}

function update(): void {
  render();
  void calculate();
}

function select(selection: Selection): void {
  current.selection = selection;
  render();
}

function change(variant: Variant, session?: string): void {
  current.change(variant, session);
  update();
}

async function insertBreak(surface: Surface, positionMm: number): Promise<void> {
  const target = current;
  const before = target.variant;
  const sections = await insertPanelBreak(before[surface].sections, positionMm).catch(() => undefined);
  if (!sections || target !== current || target.variant !== before) return;
  current.selection = { surface, index: sections.findIndex((s) => s.positionMm === positionMm) };
  change(withSections(before, surface, sections));
}

function insertBreakInWidestPanel(): void {
  const { surface } = current.selection;
  void insertBreak(surface, centerOfWidestPanelMm(current.variant[surface].sections));
}

function deleteBreak(): void {
  const { variant, selection } = current;
  if (isPanelBreak(variant[selection.surface].sections, selection.index)) {
    change(withoutPanelBreak(variant, selection));
  }
}

function travel(direction: "undo" | "redo"): void {
  if (drawing.isDragging) return;
  current[direction]();
  update();
  inspector.endInput();
}

function toggleTheme(): void {
  setTheme(document.documentElement.dataset["theme"] === "blueprint" ? "paper" : "blueprint");
  localStorage.setItem("theme", document.documentElement.dataset["theme"]!);
}

function setTheme(theme: string): void {
  document.documentElement.dataset["theme"] = theme;
}

function toggleLanguage(): void {
  language = language === "de" ? "en" : "de";
  localStorage.setItem("language", language);
  renderFrame();
  render();
}

/** Builds everything that changes only with the language or the open model. */
function renderFrame(): void {
  const t = texts[language];
  document.documentElement.lang = language;
  byId("models-title").textContent = t.models;
  byId("not-saved").textContent = t.notSaved;
  byId("drawing").ariaLabel = t.drawing;
  byId("inspector").ariaLabel = t.inputs;
  byId("views").ariaLabel = t.views;
  for (const id of ["undo", "redo"] as const) {
    byId(id).title = t[id];
    byId(id).ariaLabel = t[id];
  }

  byId("models").replaceChildren(
    ...documents.map((doc) => {
      const button = element("button", { type: "button", textContent: doc.name, ariaPressed: String(doc === current) });
      button.addEventListener("click", () => {
        inspector.endInput();
        current = doc;
        result = undefined;
        renderFrame();
        update();
      });
      return button;
    }),
  );
  byId("views").replaceChildren(
    ...t.viewNames.map((name, i) =>
      element("button", { type: "button", textContent: name, ariaPressed: String(i === 0), disabled: i > 0, title: i > 0 ? t.later : "" }),
    ),
  );

  resultCells = [];
  byId("results").replaceChildren(
    ...RESULTS.map(([term, , , provisional]) => {
      const [name, explanation] = t.terms[term] as [string, string];
      const value = element("b");
      resultCells.push(value);
      const caption = element("span", {}, name, infoButton(name, explanation, t.explain(name)));
      const cell = element("div", {}, caption, value);
      if (provisional) cell.append(element("small", { textContent: t.provisional }));
      return cell;
    }),
  );
  void setMenu(t.menu).catch((error: unknown) => console.error("setMenu failed", error));
}

const prefersDark = window.matchMedia("(prefers-color-scheme: dark)");
const systemTheme = () => (prefersDark.matches ? "blueprint" : "paper");
setTheme(localStorage.getItem("theme") ?? systemTheme());
prefersDark.addEventListener("change", () => {
  if (!localStorage.getItem("theme")) setTheme(systemTheme());
});
if (navigator.platform.startsWith("Mac")) document.documentElement.dataset["os"] = "mac";

byId("undo").addEventListener("click", () => travel("undo"));
byId("redo").addEventListener("click", () => travel("redo"));

const menuActions: Record<string, () => void> = {
  undo: () => travel("undo"),
  redo: () => travel("redo"),
  theme: toggleTheme,
  language: toggleLanguage,
  insertBreak: insertBreakInWidestPanel,
  deleteBreak,
};
void onMenu((id) => menuActions[id]?.());

renderFrame();
update();
