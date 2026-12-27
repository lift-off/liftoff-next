import { AirfoilPage } from "./airfoils.ts";
import {
  airfoilOutline,
  changePreferences,
  closeModel,
  closeWindow,
  designModel,
  findAirfoils,
  importAirfoils,
  insertPanelBreak,
  loadSettings,
  onCloseRequested,
  onMenu,
  onSettings,
  openFiles,
  openSamples,
  reloadModels,
  saveModel,
  setMenu,
  showWindow,
  suggestedTail,
} from "./backend.ts";
import type { AirfoilImport, DesignResult, FileProblem, Settings } from "./backend.ts";
import { ModelDocument, replaceAirfoil } from "./document.ts";
import { ask, byId, element } from "./dom.ts";
import { Drawing } from "./drawing.ts";
import { HelpPane, VIEW_HELP, helpButton, infoButton, openHelp } from "./help.ts";
import type { HelpTarget } from "./help.ts";
import { Inspector } from "./inspector.ts";
import {
  VIEWS,
  centerOfWidestPanelMm,
  isPanelBreak,
  isStrengthView,
  sectionsOf,
  withAirfoil,
  withSections,
  withoutPanelBreak,
} from "./model.ts";
import type { Selection, StabilityLevel, Surface, Variant, View } from "./model.ts";
import { ModelView, lookButtons, newLook } from "./modelview.ts";
import { Panel } from "./panel.ts";
import { languageOf, markSystem, showTheme, themeOf } from "./preferences.ts";
import { ReportPage } from "./reports.ts";
import { problemText, sectionName, texts } from "./texts.ts";
import type { Term } from "./texts.ts";
import { UpdateCard } from "./updates.ts";
import { ZOOM_STEP } from "./zoom.ts";

const MAX_LISTED_NAMES = 8;

const RESULTS: { term: Term; unit: string; decimals: number; value(result: DesignResult): number | undefined }[] = [
  { term: "centerOfGravityMm", unit: "mm", decimals: 0, value: (r) => r.stability?.centersOfGravityMm[level] },
  { term: "neutralPointMm", unit: "mm", decimals: 0, value: (r) => r.stability?.neutralPointMm },
  { term: "massG", unit: "g", decimals: 0, value: (r) => r.overview?.massG },
  { term: "areaDm2", unit: "dm²", decimals: 1, value: (r) => r.overview?.areaDm2 },
  { term: "aspectRatio", unit: "", decimals: 1, value: (r) => r.overview?.aspectRatio },
  { term: "bestGlideRatio", unit: "", decimals: 1, value: (r) => r.overview?.bestGlideRatio?.value },
];

let settings = await loadSettings();
/** In the order of the sidebar. The samples come first here and are never removed. */
let documents = (await openSamples()).map((model) => new ModelDocument(model, "sample"));
let current = documents[0]!;
let result: DesignResult | undefined;
let level: StabilityLevel = "safe";
let view: View = "form";
let stationMm = 0;
let language = languageOf(settings);
let resultCells: { value: HTMLElement; note: HTMLElement }[] = [];

const events = { select, change };
const drawing = new Drawing(byId<SVGSVGElement>("drawing"), { ...events, insertBreak });
const look = newLook(false);
const modelView = new ModelView(byId<SVGSVGElement>("model-3d"), look, 40);
const inspector = new Inspector(byId("inspector"), {
  ...events,
  selectLevel(selected) {
    level = selected;
    render();
  },
  insertBreak: () => insertBreakInWidestPanel(),
  deleteBreak: () => deleteBreak(),
  addTail: () => void addTail(),
  chooseAirfoil: () => {
    const airfoil = current.history.variant.wing.sections[wingSection()]!.airfoil;
    openAirfoils(current.missingAirfoils.find((name) => name === airfoil));
  },
});

const airfoilPage = new AirfoilPage(byId("airfoils"), {
  choose(airfoil) {
    if (missingToReplace !== undefined && airfoil !== undefined) replaceAirfoil(current, missingToReplace, airfoil);
    else current.history.change(withAirfoil(current.history.variant, wingSection(), airfoil));
    closeAirfoils();
  },
  close: () => closeAirfoils(),
  importAirfoils: (fromFolder) => void exclusively(() => importOwnAirfoils(fromFolder)),
  polarsAdded: update,
});
let missingToReplace: string | undefined;

const reportLook = newLook(true);
const reportPage = new ReportPage(byId("reports"), { close: () => closeReports() });

const helpPane = new HelpPane(byId("help"), language, texts[language]);

function currentHelp(): HelpTarget {
  if (airfoilPage.isOpen) return "airfoils";
  return reportPage.isOpen ? "reports" : VIEW_HELP[view];
}

function zoom(factor: number | "reset"): void {
  const target = look.is3d ? modelView : drawing;
  if (factor === "reset") target.resetZoom();
  else target.zoom(factor);
}

/** Another page covers the drawing. */
function isCovered(): boolean {
  return airfoilPage.isOpen || reportPage.isOpen;
}

async function openReports(): Promise<void> {
  finishInput();
  const doc = current;
  const { variant } = doc.history;
  const variants = await Promise.all(
    doc.variants.map(async (other) => ({ variant: other, result: await designOf(doc.id, other) })),
  );
  const rootOutline = await loadOutline(doc.id, variant.wing.sections[0]!.airfoil);
  if (doc !== current || variant !== doc.history.variant) return;
  airfoilPage.close();
  byId("model").hidden = true;
  const t = texts[language];
  reportPage.open({
    modelName: doc.name,
    variant,
    variants,
    result: variants.find((other) => other.variant === variant)!.result,
    rootOutline,
    look: reportLook,
    isClassic: settings.calculationMode === "classic",
    date: new Date().toLocaleDateString(navigator.language.startsWith(language) ? navigator.language : language, { dateStyle: "medium" }),
    t,
    format,
  });
  renderFrame();
}

function closeReports(): void {
  reportPage.close();
  byId("model").hidden = false;
  renderFrame();
  update();
}

/** The horizontal tail has no airfoil, so the page then shows the one of the wing root. */
function wingSection(): number {
  const { surface, index } = current.history.selection;
  return surface === "wing" ? index : 0;
}

function wingSectionName(): string {
  return sectionName(texts[language], current.history.variant.wing.sections.length, wingSection());
}

/** With a `missing` airfoil, the choice replaces it in the whole model. */
function openAirfoils(missing?: string): void {
  finishInput();
  reportPage.close();
  missingToReplace = missing;
  const { sections } = current.history.variant.wing;
  const { chordMm, airfoil } = sections[wingSection()]!;
  byId("model").hidden = true;
  airfoilPage.open({
    documentId: current.id,
    documentName: current.name,
    variants: current.variants,
    place: {
      section: wingSectionName(),
      chordMm,
      current: airfoil !== undefined && current.missingAirfoils.includes(airfoil) ? undefined : airfoil,
      missing,
      canBlend: airfoil !== undefined && isPanelBreak(sections, wingSection()),
    },
    t: texts[language],
    format,
  });
  renderFrame();
  render();
}

function closeAirfoils(): void {
  airfoilPage.close();
  byId("model").hidden = false;
  renderFrame();
  update();
}

const panel = new Panel(byId("panel"), {
  selectStation(positionMm) {
    stationMm = positionMm;
    render();
  },
});

/** Airfoil outlines by document and name. */
const outlines = new Map<string, [number, number][]>();

function rootOutline(): [number, number][] | undefined {
  const name = current.history.variant.wing.sections[0]!.airfoil;
  if (view !== "centerOfGravity" || name === undefined) return undefined;
  return outlines.get(`${current.id}|${name}`);
}

async function loadOutline(id: number, name: string | undefined): Promise<[number, number][] | undefined> {
  if (name === undefined) return undefined;
  const key = `${id}|${name}`;
  const outline = outlines.get(key) ?? (await airfoilOutline(id, name));
  if (outline) outlines.set(key, outline);
  return outline ?? undefined;
}

function format(value: number, decimals = 1, minDecimals = 0): string {
  const locale = navigator.language.startsWith(language) ? navigator.language : language;
  // Adding 0 turns -0 into 0.
  const rounded = Number(value.toFixed(decimals)) + 0;
  return rounded.toLocaleString(locale, {
    minimumFractionDigits: minDecimals,
    maximumFractionDigits: decimals,
    useGrouping: false,
  });
}

function render(): void {
  for (const [doc, button] of modelButtons) button.classList.toggle("unsaved", doc.isUnsaved);
  // The drawing has no size while another page covers it.
  if (isCovered()) return;
  const { variant, canUndo, canRedo } = current.history;
  let { selection } = current.history;
  // The horizontal tail has no spar.
  if (isStrengthView(view) && selection.surface !== "wing") selection = { surface: "wing", index: 0 };
  const state = { view, variant, selection, result, level, stationMm, t: texts[language], format };
  const { missingAirfoils } = current;
  inspector.update({ ...state, missingAirfoils });
  byId<HTMLButtonElement>("undo").disabled = !canUndo;
  byId<HTMLButtonElement>("redo").disabled = !canRedo;
  byId<HTMLButtonElement>("save").disabled = !current.isUnsaved;
  renderNotice(missingAirfoils);
  for (const [i, { term, unit, decimals, value }] of RESULTS.entries()) {
    const number = result && value(result);
    const cell = resultCells[i]!;
    cell.value.textContent = number === undefined ? "–" : `${format(number, decimals, decimals)} ${unit}`;
    cell.note.textContent = warning(term) ?? "";
  }
  panel.update({ ...state, rootOutline: rootOutline() });
  // Last, because the texts above decide how much room is left for the drawing.
  if (look.is3d) modelView.update(variant);
  else drawing.update(state);
}

/** Shows what is left to do after an import. */
function renderNotice(missingAirfoils: string[]): void {
  const t = texts[language];
  const { notes } = current;
  const lines = [...new Set(notes.map((note) => t.notes[note.kind]("airfoil" in note ? note.airfoil : note.variant)))];
  if (missingAirfoils.length > 0) lines.push(t.missingAirfoils(missingAirfoils.join(", ")));
  const notice = byId("notice");
  notice.hidden = lines.length === 0;
  const content = lines.join("\n");
  if (notice.dataset["content"] === content) return;
  notice.dataset["content"] = content;

  const buttons: HTMLElement[] = [];
  const addButton = (textContent: string, action: () => void) => {
    const button = element("button", { type: "button", textContent });
    button.addEventListener("click", action);
    buttons.push(button);
  };
  for (const name of missingAirfoils) addButton(t.replaceAirfoil(name), () => openAirfoils(name));
  if (missingAirfoils.length > 0) addButton(t.chooseFolder, () => void chooseAirfoilFolder());
  if (notes.length > 0) {
    addButton(t.dismiss, () => {
      current.notes = [];
      render();
    });
  }
  notice.replaceChildren(element("ul", {}, ...lines.map((textContent) => element("li", { textContent }))), ...buttons);
}

function warning(term: Term): string | undefined {
  const { warnings } = texts[language];
  if (term === "bestGlideRatio" && result?.overview?.bestGlideRatio?.isUncertain) return warnings.outsidePolars;
  if (term !== "centerOfGravityMm") return undefined;
  if (result?.problem) return problemText(texts[language], result.problem, format);
  const stability = result?.stability;
  return stability && stability.centersOfGravityMm[level] >= stability.neutralPointMm ? warnings.unstable : undefined;
}

function designOf(id: number, variant: Variant): Promise<DesignResult> {
  return designModel(id, variant).catch(() => ({ problem: { kind: "other" } }));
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
    const { variant } = current.history;
    result = await designOf(current.id, variant);
    if (view === "centerOfGravity") await loadOutline(current.id, variant.wing.sections[0]!.airfoil);
  }
  calculating = false;
  render();
}

function update(): void {
  render();
  void calculate();
}

function select(selection: Selection): void {
  current.history.selection = selection;
  render();
}

function change(variant: Variant, session?: string): void {
  current.history.change(variant, session);
  update();
}

async function insertBreak(surface: Surface, positionMm: number): Promise<void> {
  const target = current.history;
  const before = target.variant;
  const sections = await insertPanelBreak(sectionsOf(before, surface), positionMm);
  if (!sections || target !== current.history || target.variant !== before) return;
  target.selection = { surface, index: sections.findIndex((s) => s.positionMm === positionMm) };
  change(withSections(before, surface, sections));
}

function insertBreakInWidestPanel(): void {
  const { variant, selection } = current.history;
  void insertBreak(selection.surface, centerOfWidestPanelMm(sectionsOf(variant, selection.surface)));
}

function deleteBreak(): void {
  const { variant, selection } = current.history;
  if (isPanelBreak(sectionsOf(variant, selection.surface), selection.index)) {
    change(withoutPanelBreak(variant, selection));
  }
}

async function addTail(): Promise<void> {
  const target = current.history;
  const before = target.variant;
  const horizontalTail = await suggestedTail(current.id, before);
  if (!horizontalTail || target !== current.history || target.variant !== before) return;
  change({ ...before, horizontalTail });
}

/** Ends drags and typing. Must run before anything that replaces or saves the shown variant. */
function finishInput(): void {
  drawing.cancelDrag();
  inspector.endInput();
}

function show(doc: ModelDocument, history = doc.history): void {
  finishInput();
  airfoilPage.close();
  reportPage.close();
  byId("model").hidden = false;
  current = doc;
  current.history = history;
  drawing.resetZoom();
  modelView.resetZoom();
  result = undefined;
  renderFrame();
  update();
}

let isBusy = false;

/** Runs one file action at a time, so that dialogs never pile up. */
async function exclusively(action: () => Promise<unknown>): Promise<void> {
  if (isBusy) return;
  isBusy = true;
  try {
    finishInput();
    await action();
  } finally {
    isBusy = false;
  }
}

function tell(message: string): Promise<unknown> {
  return ask(message, [texts[language].ok]);
}

async function open(onlyOld: boolean): Promise<void> {
  const { models, failed } = await openFiles(onlyOld);
  const opened = models.map((model) => {
    const known = documents.find(({ id }) => id === model.id);
    return known ?? new ModelDocument(model, model.isSaved ? "file" : "imported");
  });
  documents = [...new Set([...documents, ...opened])];
  if (opened[0]) show(opened[0]);
  if (failed.length > 0) {
    const { fileProblems } = texts[language];
    await tell(failed.map(({ fileName, problem }) => `${fileName}: ${fileProblems[problem]}`).join("\n"));
  }
}

async function chooseAirfoilFolder(): Promise<void> {
  await exclusively(async () => {
    const wanted = current;
    const incomplete = documents.filter((doc) => doc.missingAirfoils.length > 0);
    const models = await findAirfoils(incomplete.map(({ id }) => id));
    if (!models) return;
    for (const model of models) incomplete.find(({ id }) => id === model.id)?.updateAirfoils(model);
    update();
    const missing = wanted.missingAirfoils;
    if (missing.length > 0) await tell(texts[language].stillMissing(missing.join(", ")));
  });
}

/** Imports airfoils into the library. The airfoil analysis then computes missing polars. */
async function importOwnAirfoils(fromFolder: boolean): Promise<void> {
  const t = texts[language];
  let report: AirfoilImport | null;
  try {
    report = await importAirfoils(fromFolder);
  } catch (error) {
    await tell(t.fileProblems[error as FileProblem] ?? String(error));
    return;
  }
  if (!report) return;
  for (const model of await reloadModels(documents.map(({ id }) => id))) {
    documents.find(({ id }) => id === model.id)?.updateAirfoils(model);
  }
  const { imported, alreadyThere, nameTaken, outlineUnclear, failed } = report;
  const shown = imported[0] ?? alreadyThere[0];
  if (shown !== undefined) airfoilPage.showImported(shown);
  airfoilPage.computePolars(imported);
  const lines = [
    t.imported(imported.length),
    alreadyThere.length > 0 ? t.alreadyThere(alreadyThere.length) : "",
    nameTaken.length > 0 ? t.nameTaken(shortList(nameTaken)) : "",
    outlineUnclear.length > 0 ? t.checkOutlines(shortList(outlineUnclear)) : "",
    failed.length > 0 ? t.notImported(shortList(failed)) : "",
  ];
  await tell(lines.filter(Boolean).join("\n"));
}

function shortList(names: string[]): string {
  const rest = names.length - MAX_LISTED_NAMES;
  return names.slice(0, MAX_LISTED_NAMES).join(", ") + (rest > 0 ? ` ${texts[language].more(rest)}` : "");
}

/** Gives false if the model is still not saved. */
async function save(doc: ModelDocument, isCopy = false): Promise<boolean> {
  const t = texts[language];
  const { name, origin, variants } = doc;
  let mayOverwrite = false;
  for (;;) {
    try {
      const model = await saveModel(doc.id, variants, isCopy, mayOverwrite);
      if (!model) return false;
      doc.markSaved(model, variants);
      break;
    } catch (error) {
      const problem = error as FileProblem;
      if (problem !== "changedOutside") {
        await tell(t.fileProblems[problem] ?? String(error));
        return false;
      }
      if ((await ask(t.askOverwrite(name), [t.cancel, t.overwrite])) !== 1) return false;
      mayOverwrite = true;
    }
  }
  if (origin === "sample") {
    const fresh = (await openSamples(name)).map((model) => new ModelDocument(model, "sample"));
    documents = [...documents.flatMap((other) => (other === doc ? fresh : [other])), doc];
  }
  renderFrame();
  render();
  return true;
}

/** Gives false if the user wants to go on working. */
async function maySafelyClose(closing: ModelDocument[]): Promise<boolean> {
  const unsaved = closing.filter((doc) => doc.isUnsaved);
  if (unsaved.length === 0) return true;
  const t = texts[language];
  const answer = await ask(t.askSave(unsaved.map(({ name }) => name).join("\n")), [t.discard, t.cancel, t.save]);
  if (answer === 0) return true;
  if (answer !== 2) return false;
  for (const doc of unsaved) {
    if (!(await save(doc))) return false;
  }
  return true;
}

async function close(): Promise<void> {
  const doc = current;
  if (doc.origin === "sample" || !(await maySafelyClose([doc]))) return;
  documents = documents.filter((other) => other !== doc);
  show(documents.at(-1)!);
  await closeModel(doc.id);
}

async function quit(): Promise<void> {
  if (await maySafelyClose(documents)) await closeWindow();
}

function travel(direction: "undo" | "redo"): void {
  if (drawing.isDragging || isCovered()) return;
  current.history[direction]();
  update();
  inspector.endInput();
}

function showView(selected: View): void {
  finishInput();
  view = selected;
  reportPage.close();
  closeAirfoils();
}

function showLook(is3d: boolean): void {
  finishInput();
  look.is3d = is3d;
  renderFrame();
  render();
}

/** Commands for the drawing do nothing while another page covers it. */
function inDrawing(action: () => void): () => void {
  return () => {
    if (!isCovered()) action();
  };
}

function toggleTheme(): void {
  const { language, calculationMode } = settings;
  const theme = themeOf(settings) === "blueprint" ? "paper" : "blueprint";
  changePreferences({ language, theme, calculationMode }).catch((error: unknown) => console.error("changePreferences failed", error));
}

function openSettings(): void {
  void showWindow("settings", texts[language].settings.title);
}

async function applySettings(changed: Settings): Promise<void> {
  const before = settings;
  settings = changed;
  showTheme(() => settings);
  if (languageOf(settings) !== language) {
    language = languageOf(settings);
    airfoilPage.translate(texts[language], wingSectionName());
    helpPane.translate(language, texts[language]);
  }
  if (settings.airfoilFolder !== before.airfoilFolder) {
    outlines.clear();
    for (const model of await reloadModels(documents.map(({ id }) => id))) {
      documents.find(({ id }) => id === model.id)?.updateAirfoils(model);
    }
  }
  renderFrame();
  update();
  if (reportPage.isOpen) void openReports();
}

let modelButtons = new Map<ModelDocument, HTMLButtonElement>();

/** Builds everything that changes only with the language or the open model. */
function renderFrame(): void {
  const t = texts[language];
  document.documentElement.lang = language;
  byId("models-title").textContent = t.models;
  byId("samples-title").textContent = t.samples;
  byId("about-samples").textContent = t.aboutSamples;
  byId("library-title").textContent = t.libraryAirfoils;
  byId("show-airfoils").textContent = t.airfoils;
  byId("show-airfoils").ariaPressed = String(airfoilPage.isOpen);
  byId("open").textContent = t.open;
  byId("import").textContent = t.import;
  byId("show-reports").textContent = t.reports.open;
  byId("save").textContent = t.save;
  byId("title").textContent = current.name;
  byId("drawing").ariaLabel = t.drawing;
  byId("inspector").ariaLabel = t.inputs;
  byId("views").ariaLabel = t.views;
  for (const id of ["undo", "redo"] as const) {
    byId(id).title = t[id];
    byId(id).ariaLabel = t[id];
  }

  modelButtons = new Map(
    documents.map((doc) => {
      const { name } = doc;
      const button = element("button", { type: "button", textContent: name, ariaPressed: String(doc === current && !airfoilPage.isOpen) });
      button.addEventListener("click", () => show(doc));
      return [doc, button];
    }),
  );
  const buttonsOf = (isSample: boolean) =>
    [...modelButtons].filter(([doc]) => (doc.origin === "sample") === isSample).map(([, button]) => button);
  byId("models").replaceChildren(...buttonsOf(false));
  byId("samples").replaceChildren(...buttonsOf(true));
  for (const button of modelButtons.values()) {
    if (button.scrollWidth > button.clientWidth) button.title = button.textContent ?? "";
  }

  const variants = byId<HTMLSelectElement>("variants");
  variants.ariaLabel = t.variant;
  variants.hidden = current.histories.length < 2;
  variants.replaceChildren(
    ...current.histories.map(({ variant }, i) =>
      element("option", { value: String(i), textContent: variant.name || `${t.variant} ${i + 1}` }),
    ),
  );
  variants.value = String(current.histories.indexOf(current.history));
  byId("views").replaceChildren(
    ...VIEWS.map((name) => {
      const button = element("button", { type: "button", textContent: t.viewNames[name], ariaPressed: String(name === view) });
      button.addEventListener("click", () => showView(name));
      return button;
    }),
  );

  byId("drawing").toggleAttribute("hidden", look.is3d);
  byId("model-3d").toggleAttribute("hidden", !look.is3d);
  byId("model-3d").ariaLabel = t.model3d;
  byId("model-hint").hidden = !look.is3d;
  byId("model-hint").textContent = `${t.turnHint}\n${t.assumedParts}`;
  byId("mode-note").hidden = settings.calculationMode === "modern";
  byId("mode-note").textContent = t.classicMode;
  byId("mode-note").title = t.classicModeHint;
  byId("help-place").replaceChildren(helpButton(t, VIEW_HELP[view]));
  for (const [id, label] of [["zoom-in", t.menu.zoomIn], ["zoom-out", t.menu.zoomOut], ["zoom-reset", t.menu.zoomReset]] as const) {
    byId(id).title = label;
    byId(id).ariaLabel = label;
  }
  byId("zoom-reset").textContent = t.zoomReset;
  byId("looks").ariaLabel = t.look;
  byId("looks").replaceChildren(...lookButtons(t, look.is3d, showLook));

  resultCells = [];
  byId("results").replaceChildren(
    ...RESULTS.map(({ term }) => {
            const value = element("b");
      const note = element("small");
      resultCells.push({ value, note });
      const caption = element("span", {}, t.terms[term][0]!, infoButton(t, term));
      return element("div", {}, caption, value, note);
    }),
  );
  void setMenu(t.menu).catch((error: unknown) => console.error("setMenu failed", error));
}

showTheme(() => settings);
markSystem();

const updateCard = new UpdateCard(settings, (action) =>
  exclusively(async () => {
    if (await maySafelyClose(documents)) await action();
  }),
);

byId("show-airfoils").addEventListener("click", () => menuActions["airfoils"]!());
byId("show-reports").addEventListener("click", () => void openReports());
byId("mode-note").addEventListener("click", openSettings);
byId("zoom-in").addEventListener("click", () => zoom(ZOOM_STEP));
byId("zoom-out").addEventListener("click", () => zoom(1 / ZOOM_STEP));
byId("zoom-reset").addEventListener("click", () => zoom("reset"));
byId("undo").addEventListener("click", () => travel("undo"));
byId("redo").addEventListener("click", () => travel("redo"));

byId<HTMLSelectElement>("variants").addEventListener("change", (e) => {
  show(current, current.histories[Number((e.target as HTMLSelectElement).value)]);
});

const fileActions = {
  open: () => exclusively(() => open(false)),
  import: () => exclusively(() => open(true)),
  save: () => exclusively(() => save(current)),
};
for (const [id, action] of Object.entries(fileActions)) byId(id).addEventListener("click", () => void action());

const menuActions: Record<string, () => void> = {
  ...fileActions,
  saveAs: () => void exclusively(() => save(current, true)),
  print: () => {
    if (reportPage.isOpen) reportPage.print();
    else void openReports();
  },
  close: () => void exclusively(close),
  quit: () => void exclusively(quit),
  ...Object.fromEntries(VIEWS.map((name) => [name, () => showView(name)])),
  undo: () => travel("undo"),
  redo: () => travel("redo"),
  about: () => void showWindow("about", texts[language].menu.about),
  checkForUpdates: () => void updateCard.check(),
  settings: openSettings,
  theme: toggleTheme,
  airfoils: () => {
    if (!airfoilPage.isOpen) openAirfoils();
  },
  zoomIn: inDrawing(() => zoom(ZOOM_STEP)),
  zoomOut: inDrawing(() => zoom(1 / ZOOM_STEP)),
  zoomReset: inDrawing(() => zoom("reset")),
  help: () => openHelp(currentHelp()),
  firstSteps: () => openHelp("first-steps"),
  insertBreak: inDrawing(insertBreakInWidestPanel),
  deleteBreak: inDrawing(deleteBreak),
};
void onCloseRequested(() => void exclusively(quit));
void onMenu((id) => menuActions[id]?.());
void onSettings((changed) => void applySettings(changed));

renderFrame();
update();
