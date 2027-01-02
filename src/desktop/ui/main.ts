import { AirfoilPage } from "./airfoils.ts";
import { ComparisonPage } from "./comparison.ts";
import type { ComparedVariant } from "./comparison.ts";
import {
  airfoilDetails,
  airfoilOutline,
  changePreferences,
  closeModel,
  copyModel,
  chooseFolder,
  chooseOldLiftoff,
  closeWindow,
  copyOldLiftoff,
  createModel,
  deleteModel,
  deleteOwnModel,
  describeModel,
  designModel,
  exportAirfoil,
  exportToWingDesigner,
  endWelcome,
  findAirfoils,
  findOldAirfoils,
  findOldLiftoff,
  followInHelp,
  importFromWingDesigner,
  insertPanelBreak,
  loadAbout,
  loadSettings,
  onCloseRequested,
  onMenu,
  onOpenRequested,
  onSettings,
  installSkill,
  openFiles,
  openLink,
  openOwnModel,
  openRequested,
  openSamples,
  ownModels,
  readOutsideChanges,
  reloadModels,
  saveModel,
  savePlan,
  setMenu,
  shouldOfferSkill,
  showHelp,
  showModelFile,
  undoDelete,
  showWindow,
} from "./backend.ts";
import type { CalculationMode, CopiedFiles, DesignResult, FailedFile, FileProblem, OpenedFiles, OwnModel, PlanFormat, Settings } from "./backend.ts";
import { ModelDocument, replaceAirfoil } from "./document.ts";
import { askModelDetails } from "./modeldetails.ts";
import { ask, askText, byId, element } from "./dom.ts";
import { Drawing } from "./drawing.ts";
import { ISSUE_FORMS, issueLink, mailLink } from "./feedback.ts";
import { VIEW_HELP, helpButton, infoButton, onOpenHelp, openHelp } from "./help.ts";
import type { HelpTarget } from "./help.ts";
import { Inspector } from "./inspector.ts";
import {
  VIEWS,
  centerOfWidestPanelMm,
  isPanelBreak,
  isSameDesign,
  isStrengthView,
  sectionsOf,
  withAirfoil,
  withSections,
  withSuggestedTail,
  withSuggestions,
  withToggledBreak,
  withWingAirfoil,
  withoutAdoptedBalance,
  withoutPanelBreak,
} from "./model.ts";
import type { Selection, StabilityLevel, Surface, Variant, View } from "./model.ts";
import { ModelsPage } from "./models.ts";
import type { ModelTarget } from "./models.ts";
import { ModelView, lookButtons, newLook } from "./modelview.ts";
import { OwnAirfoils } from "./ownairfoils.ts";
import { Panel } from "./panel.ts";
import { languageOf, markSystem, showTheme, themeOf } from "./preferences.ts";
import { QuickDesign } from "./quickdesign.ts";
import { ReportPage } from "./reports.ts";
import { assumedParts, parseNumber, problemText, sectionName, surfaceName, texts } from "./texts.ts";
import type { Term } from "./texts.ts";
import { Tour } from "./tour.ts";
import { UndoNotice } from "./undonotice.ts";
import { UpdateCard } from "./updates.ts";
import { Welcome } from "./welcome.ts";
import { SparBuildPage } from "./sparbuild.ts";
import type { SparBuildState } from "./sparbuild.ts";
import { TestFlightView } from "./testflight.ts";
import { WakeLock } from "./wakelock.ts";
import { ZOOM_STEP } from "./zoom.ts";

const WEBSITE = "https://www.idev.ch";

const RESULTS: { term: Term; unit: string; decimals: number; value(result: DesignResult): number | undefined }[] = [
  { term: "centerOfGravityMm", unit: "mm", decimals: 0, value: (r) => r.stability?.centersOfGravityMm[level] },
  { term: "neutralPointMm", unit: "mm", decimals: 0, value: (r) => r.stability?.neutralPointMm },
  { term: "massG", unit: "g", decimals: 0, value: (r) => r.overview?.massG },
  { term: "areaDm2", unit: "dm²", decimals: 1, value: (r) => r.overview?.areaDm2 },
  { term: "aspectRatio", unit: "", decimals: 1, value: (r) => r.overview?.aspectRatio },
  { term: "bestGlideRatio", unit: "", decimals: 1, value: (r) => r.overview?.bestGlideRatio?.value },
];

/** A cloud changes files without telling the app. */
const OUTSIDE_CHANGES_INTERVAL_MS = 15_000;

let settings = await loadSettings();
/** In the order of the models page. The samples come first here and are never removed. */
let documents = (await openSamples()).map((model) => new ModelDocument(model, "sample"));
/** `undefined` until Liftoff has read the files. */
let ownFiles: OwnModel[] | undefined;
let current = documents[0]!;
let result: DesignResult | undefined;
let level: StabilityLevel = "safe";
let view: View = "design";
let stationMm = 0;
let language = languageOf(settings);
let resultCells: { value: HTMLElement; note: HTMLElement }[] = [];

const events = { select, change };
const drawing = new Drawing(byId<SVGSVGElement>("drawing"), { ...events, insertBreak });
const look = newLook(true);
const modelView = new ModelView(byId<SVGSVGElement>("model-3d"), look, 40);
const inspector = new Inspector(byId("inspector"), {
  ...events,
  selectLevel(selected) {
    level = selected;
    render();
  },
  insertBreak: () => insertBreakInWidestPanel(),
  deleteBreak: () => deleteBreak(),
  removeAdoptedBalance: () => change(withoutAdoptedBalance(current.history.variant)),
  chooseAirfoil: () => {
    const airfoil = current.history.variant.wing.sections[wingSection()]!.airfoil;
    openAirfoils(current.missingAirfoils.find((name) => name === airfoil));
  },
});

const testFlight = new TestFlightView(
  { drawing: byId<SVGSVGElement>("flight"), verdict: byId("verdict"), inputs: byId("flight-inputs") },
  { adopt: (variant) => change(variant) },
);

const airfoilPage = new AirfoilPage(byId("airfoils"), {
  choose(airfoil, { isWholeWing }) {
    if (isWholeWing && airfoil !== undefined) void useAirfoil(airfoil);
    else if (missingToReplace !== undefined && airfoil !== undefined) replaceAirfoil(current, missingToReplace, airfoil);
    else if (airfoil !== undefined) void useAirfoil(airfoil, wingSection());
    else current.history.change(withAirfoil(current.history.variant, wingSection(), undefined));
    closeAirfoils();
  },
  close: () => {
    if (airfoilPage.isLibrary) showModels();
    else closeAirfoils();
  },
  create: () => void exclusively(() => ownAirfoils.create()),
  edit: (name, isCopy) => void exclusively(() => ownAirfoils.edit(name, isCopy)),
  export: (name) =>
    void exclusively(() => exportAirfoil(airfoilOwner(), name).catch((error: unknown) => tell(problemOf(error)))),
  delete: (name) => void exclusively(() => ownAirfoils.delete(name)),
  importAirfoils: (fromFolder) => void exclusively(() => ownAirfoils.import(fromFolder)),
  polarsAdded: update,
});
const ownAirfoils = new OwnAirfoils(airfoilPage, {
  model: airfoilOwner,
  look: () => ({ t: texts[language], format }),
  usersOf: (airfoil) => documents.filter((doc) => doc.variants.some(({ wing }) => wing.sections.some((section) => section.airfoil === airfoil))).map(({ id }) => id),
  async changed(isInModel) {
    if (isInModel) current.markAirfoilChanged();
    outlines.clear();
    await reloadAirfoils();
    update();
  },
  deleted: (airfoil) => undoNotice.show(airfoil, texts[language]),
});
let missingToReplace: string | undefined;

/** The model whose airfoils the page shows. Without one, only the library changes. */
function airfoilOwner(): number | undefined {
  return airfoilPage.isLibrary ? undefined : current.id;
}

const quickDesign = new QuickDesign(byId("quick-inputs"), byId("next-steps"), {
  change,
  chooseAirfoil: () => openAirfoils(undefined, true),
  toggleBreak: () => change(withToggledBreak(current.history.variant)),
  suggestTail: () => change(withSuggestedTail(current.history.variant)),
  go(step) {
    if (step === "reports") {
      void openReports();
      return;
    }
    const { variant } = current.history;
    if (step === "tail" && variant.horizontalTail) current.history.selection = { surface: "horizontalTail", index: 1 };
    showView(step === "tail" ? "form" : step);
  },
});

const modelsPage = new ModelsPage(byId("models"), {
  show: showFromStart,
  create: () => void fileActions.newModel(),
  openFile: ({ path }) => void exclusively(() => open(openOwnModel(path))),
  rename: (target) => void exclusively(() => renameTarget(target)),
  copy: (target) => void exclusively(() => copyTarget(target)),
  delete: (target) => void exclusively(() => deleteTarget(target)),
});

const tour = new Tour({
  view: () => (isCovered() ? undefined : view),
  showView,
  askForName,
});

const hero = documents.find(({ name }) => name.startsWith("Nimbus")) ?? current;
const welcome = new Welcome(byId("welcome"), hero.history.variant, {
  create: () =>
    void exclusively(async () => {
      await startModel();
      tour.start(language);
    }),
  sample: startTour,
  finish: showModels,
  closed: () => void endWelcome().catch((error: unknown) => console.error("endWelcome failed", error)),
  chooseTarget: () => void exclusively(() => chooseFolder("models")),
  chooseMode: (isClassic) => void exclusively(() => chooseModeOfCopies(isClassic)),
  find: findOldLiftoff,
  choose: chooseOldLiftoff,
  findAirfoils: findOldAirfoils,
  copy: copyOldModels,
  format,
});

const reportLook = newLook(true);
const reportPage = new ReportPage(byId("reports"), {
  close: () => closeReports(),
  savePlan: (format, sheeting) => void exclusively(() => saveFullSizePlan(format, sheeting)),
});
const comparisonPage = new ComparisonPage(byId("comparison"), {
  close: () => closeComparison(),
  editVariants: () => void exclusively(editModelDetails),
});

const wakeLock = new WakeLock();
const sparBuildPage = new SparBuildPage(byId("spar-build"), {
  change: (variant) => savingSparBuild(() => change(variant)),
  save: () => void fileActions.save(),
  close: () => closeSparBuild(),
});

/** What an open help window was last told to show. */
let followedHelp: HelpTarget | undefined;
let shownInSidebar: string | undefined;
onOpenHelp((target) => {
  showHelp(target, texts[language].help.title).catch((error: unknown) => console.error("showHelp failed", error));
});

function currentHelp(): HelpTarget {
  if (modelsPage.isOpen || welcome.isOpen) return "first-steps";
  if (airfoilPage.isOpen) return "airfoils";
  if (comparisonPage.isOpen) return "files#compare";
  if (sparBuildPage.isOpen) return "spar#build";
  return reportPage.isOpen ? "reports" : VIEW_HELP[view];
}

function zoom(factor: number | "reset"): void {
  const target = look.is3d ? modelView : drawing;
  if (factor === "reset") target.resetZoom();
  else target.zoom(factor);
}

/** The other pages are about no single model. */
function isInModel(): boolean {
  return !modelsPage.isOpen && !welcome.isOpen && !airfoilPage.isLibrary;
}

/** Another page covers the drawing. */
function isCovered(): boolean {
  return !isInModel() || airfoilPage.isOpen || reportPage.isOpen || comparisonPage.isOpen || sparBuildPage.isOpen;
}

/** All variants of the model with their results. */
function resultsOf(doc: ModelDocument): Promise<ComparedVariant[]> {
  return Promise.all(
    doc.variants.map(async (variant) => {
      const result = await designOf(doc.id, variant);
      return { variant: withSuggestions(variant, result.suggestions ?? {}), result };
    }),
  );
}

async function openComparison(): Promise<void> {
  finishInput();
  const doc = current;
  const { variant } = doc.history;
  const variants = await resultsOf(doc);
  if (doc !== current || variant !== doc.history.variant || !isInModel()) return;
  airfoilPage.close();
  reportPage.close();
  hideSparBuild();
  byId("model").hidden = true;
  comparisonPage.open({ modelName: doc.name, variants, t: texts[language], format });
  renderFrame();
}

function closeComparison(): void {
  comparisonPage.close();
  byId("model").hidden = false;
  renderFrame();
  update();
}

function openSparBuild(): void {
  finishInput();
  const state = sparBuildState();
  if (!state) return;
  byId("model").hidden = true;
  wakeLock.set(true);
  sparBuildPage.open(state);
  renderFrame();
}

function sparBuildState(): SparBuildState | undefined {
  const spar = result?.spar;
  if (!spar?.rovingBuild) return undefined;
  const { variant } = current.history;
  const isUnsaved = current.isUnsaved && !savedByItself.has(current);
  return { variant, stations: spar.stations, build: spar.rovingBuild, isUnsaved, t: texts[language], format };
}

function hideSparBuild(): void {
  sparBuildPage.close();
  wakeLock.set(false);
}

function closeSparBuild(): void {
  hideSparBuild();
  byId("model").hidden = false;
  renderFrame();
  update();
}

/** Models whose laid rovings are being saved. */
const savedByItself = new Set<ModelDocument>();

/** In the workshop nobody thinks of saving. Other unsaved changes stay unsaved, and the rovings wait with them. */
function savingSparBuild(act: () => void): void {
  const doc = current;
  const { variant } = doc.history;
  const isSaving = savedByItself.has(doc);
  const canSave = doc.origin === "file" && !doc.isUnsaved;
  act();
  if (!canSave || isSaving || !isSameDesign(variant, doc.history.variant)) return;
  savedByItself.add(doc);
  void saveSparBuild(doc);
}

async function saveSparBuild(doc: ModelDocument): Promise<void> {
  // The user can lay the next roving while the file is written.
  while (doc.isUnsaved && (await save(doc)));
  savedByItself.delete(doc);
  render();
}

async function openReports(): Promise<void> {
  finishInput();
  const doc = current;
  const { variant } = doc.history;
  const variants = await resultsOf(doc);
  const shown = variants[doc.variants.indexOf(variant)]!;
  const rootOutline = await loadOutline(doc.id, variant.wing.sections[0]!.airfoil);
  if (doc !== current || variant !== doc.history.variant || !isInModel()) return;
  airfoilPage.close();
  comparisonPage.close();
  hideSparBuild();
  byId("model").hidden = true;
  const t = texts[language];
  reportPage.open({
    modelName: doc.name,
    ...shown,
    variants,
    rootOutline,
    look: reportLook,
    calculationMode: modeOf(doc),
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

/** Without an `index`, for the whole wing. */
async function useAirfoil(airfoil: string, index?: number): Promise<void> {
  const target = current.history;
  const details = await airfoilDetails(current.id, airfoil, target.variant.wing.sections[index ?? 0]!.chordMm);
  if (target !== current.history) return;
  const exact = details?.thicknessPercent;
  const thickness = exact === undefined ? undefined : Number(exact.toFixed(1));
  change(
    index === undefined
      ? withWingAirfoil(target.variant, airfoil, thickness)
      : withAirfoil(target.variant, index, airfoil, thickness),
  );
}

/** With a `missing` airfoil, the choice replaces it in the whole model. */
function openAirfoils(missing?: string, isWholeWing = false): void {
  finishInput();
  reportPage.close();
  comparisonPage.close();
  hideSparBuild();
  missingToReplace = missing;
  const { sections } = current.history.variant.wing;
  const index = isWholeWing ? 0 : wingSection();
  const { chordMm, airfoil } = sections[index]!;
  byId("model").hidden = true;
  airfoilPage.open({
    model: {
      id: current.id,
      name: current.name,
      variants: current.variants,
      place: {
        section: sectionName(texts[language], sections.length, index),
        chordMm,
        current: airfoil !== undefined && current.missingAirfoils.includes(airfoil) ? undefined : airfoil,
        missing,
        isWholeWing,
        canBlend: airfoil !== undefined && isPanelBreak(sections, index),
      },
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
  buildSpar: openSparBuild,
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
  byId("model-name").classList.toggle("unsaved", current.isUnsaved);
  if (isCovered() || view !== "testFlight") testFlight.leave();
  // The drawing has no size while another page covers it.
  if (sparBuildPage.isOpen) {
    const state = sparBuildState();
    if (state) sparBuildPage.update(state);
    else if (result && !calculating) closeSparBuild();
  }
  if (isCovered()) return;
  const { variant, canUndo, canRedo } = current.history;
  let { selection } = current.history;
  // The horizontal tail has no spar.
  if (isStrengthView(view) && selection.surface !== "wing") selection = { surface: "wing", index: 0 };
  const state = { view, variant, selection, result, level, stationMm, t: texts[language], format };
  const { missingAirfoils } = current;
  const isQuick = view === "design";
  byId("quick-inputs").hidden = !isQuick;
  byId("next-steps").hidden = !isQuick;
  byId("inspector").hidden = isQuick || view === "testFlight";
  if (isQuick) quickDesign.update({ ...state, missingAirfoils });
  else if (view === "testFlight") testFlight.update({ ...state, id: current.id, result: calculating ? undefined : result });
  else inspector.update({ ...state, missingAirfoils });
  byId<HTMLButtonElement>("undo").disabled = !canUndo;
  byId<HTMLButtonElement>("redo").disabled = !canRedo;
  byId<HTMLButtonElement>("save").disabled = !current.isUnsaved;
  renderNotice(missingAirfoils);
  for (const [i, { term, unit, decimals, value }] of RESULTS.entries()) {
    const number = result && value(result);
    const cell = resultCells[i]!;
    cell.value.textContent = number === undefined ? "–" : `${format(number, decimals, decimals)} ${unit}`;
    const problem = warning(term);
    cell.note.textContent = problem ?? adoptedNote(term) ?? "";
    cell.note.classList.toggle("quiet", problem === undefined);
  }
  panel.update({ ...state, rootOutline: rootOutline() });
  // Last, because the texts above decide how much room is left for the drawing.
  if (view !== "testFlight") {
    byId("model-hint").textContent = `${texts[language].turnHint}\n${assumedParts(texts[language], variant)}`;
    if (look.is3d) modelView.update(variant);
    else drawing.update(state);
  }
  tour.follow();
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

/** So that the value of the level beside it is not mistaken for the one that the user decided on. */
function adoptedNote(term: Term): string | undefined {
  const { centerOfGravityMm } = current.history.variant.design;
  if (term !== "centerOfGravityMm" || centerOfGravityMm === undefined) return undefined;
  return texts[language].adopted.note(format(centerOfGravityMm));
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
    const doc = current;
    const { history } = doc;
    const { variant } = history;
    result = await designOf(doc.id, variant);
    doc.settle(history, result.suggestions ?? {});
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

/** Ends drags and typing. Must run before anything that replaces or saves the shown variant. */
function finishInput(): void {
  drawing.cancelDrag();
  endRenaming();
  inspector.endInput();
  quickDesign.endInput();
  testFlight.endInput();
}

function endRenaming(): void {
  const input = byId<HTMLInputElement>("title");
  if (document.activeElement === input) input.blur();
}

function renameModel(): void {
  const input = byId<HTMLInputElement>("title");
  current.rename(input.value);
  input.value = current.name;
  render();
}

function askForName(): void {
  const input = byId<HTMLInputElement>("title");
  input.focus();
  input.select();
}

/** Starts with the overview of the model. */
function showFromStart(doc: ModelDocument): void {
  view = "design";
  look.is3d = true;
  show(doc);
}

/** Everything that the user did not enter is there before the model appears. */
async function startModel(): Promise<void> {
  const { newModel } = texts[language];
  const names = new Set(documents.map(({ name }) => name));
  let name = newModel;
  for (let n = 2; names.has(name); n++) name = `${newModel} ${n}`;
  const doc = new ModelDocument(await createModel(name), "new");
  const { suggestions } = await designOf(doc.id, doc.history.variant);
  doc.settle(doc.history, suggestions ?? {});
  documents = [...documents, doc];
  showFromStart(doc);
}

function show(doc: ModelDocument, history = doc.history): void {
  finishInput();
  tour.stop();
  welcome.close();
  modelsPage.close();
  airfoilPage.close();
  reportPage.close();
  comparisonPage.close();
  hideSparBuild();
  byId("model").hidden = false;
  current = doc;
  current.history = history;
  drawing.resetZoom();
  modelView.resetZoom();
  result = undefined;
  renderFrame();
  update();
}

async function editModelDetails(): Promise<void> {
  const doc = current;
  const details = await askModelDetails(doc, settings.calculationMode, texts[language]);
  if (!details) return;
  doc.rearrange(details.description, details.drafts);
  await changeMode(doc, details.calculationMode);
  show(doc);
}

/** Also sends the description. */
async function changeMode(doc: ModelDocument, mode: CalculationMode | null): Promise<void> {
  doc.setCalculationMode(mode);
  await describeModel(doc.id, doc.description, mode);
}

function modeOf(doc: ModelDocument): CalculationMode {
  return doc.calculationMode ?? settings.calculationMode;
}

/** The last models from the old Liftoff. */
let copies: ModelDocument[] = [];

async function chooseModeOfCopies(isClassic: boolean): Promise<void> {
  const newMode = settings.calculationMode === "modern" ? null : "modern";
  const mode = isClassic ? "classic" : newMode;
  for (const doc of copies.filter(({ calculationMode }) => calculationMode !== mode)) {
    await changeMode(doc, mode);
    await save(doc);
  }
}

/** Leaves the model. It stays open, together with its unsaved changes. */
function leaveModel(): void {
  finishInput();
  tour.stop();
  airfoilPage.close();
  reportPage.close();
  comparisonPage.close();
  hideSparBuild();
  byId("model").hidden = true;
}

function showModels(): void {
  leaveModel();
  welcome.close();
  modelsPage.open();
  renderFrame();
  void updateOwnFiles();
}

function showAirfoilLibrary(): void {
  leaveModel();
  welcome.close();
  modelsPage.close();
  airfoilPage.open({ model: undefined, t: texts[language], format });
  renderFrame();
}

/** `isLater` starts with the import from the old Liftoff. */
function openWelcome(isLater: boolean): void {
  if (isBusy) return;
  leaveModel();
  modelsPage.close();
  welcome.open(isLater);
  renderFrame();
}

/** In the shown model or, without one, in a sample. */
function startTour(): void {
  if (!isInModel()) showFromStart(documents.find(({ origin, name }) => origin === "sample" && name.startsWith("Quasar")) ?? documents[0]!);
  tour.start(language);
}

async function copyOldModels(models: number[], withAirfoils: boolean, ownVersion: string): Promise<CopiedFiles | undefined> {
  try {
    const copied = await copyOldLiftoff(models, withAirfoils, ownVersion);
    copies = copied.models.map((model) => new ModelDocument(model, "file"));
    documents = [...documents, ...copies];
    if (copied.airfoils.length > 0) await reloadAirfoils();
    await tellFailed(copied.failed);
    return copied;
  } catch (error) {
    await tell(texts[language].fileProblems[error as FileProblem] ?? String(error));
    return undefined;
  }
}

async function updateOwnFiles(): Promise<void> {
  ownFiles = await ownModels();
  if (modelsPage.isOpen) renderFrame();
}

/** Shows what other devices or programs saved. Unsaved changes stay. */
async function showOutsideChanges(): Promise<void> {
  if (isBusy || document.activeElement instanceof HTMLInputElement) return;
  const saved = documents.filter((doc) => doc.origin === "file" && !doc.isUnsaved);
  const { models, isLibraryChanged } = await readOutsideChanges(saved.map(({ id }) => id));
  for (const model of models) saved.find(({ id }) => id === model.id)?.takeOver(model);
  if (isLibraryChanged) await showChangedLibrary();
  else if (models.length > 0) update();
  if (models.length > 0) renderFrame();
  if (!modelsPage.isOpen) return;
  const files = await ownModels();
  if (JSON.stringify(files) === JSON.stringify(ownFiles)) return;
  ownFiles = files;
  renderFrame();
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
  void openRequestedFiles();
}

function tell(message: string): Promise<unknown> {
  return ask(message, [texts[language].ok]);
}

async function open(files: Promise<OpenedFiles>): Promise<void> {
  const { models, failed } = await files;
  const opened = models.map((model) => {
    const known = documents.find(({ id }) => id === model.id);
    return known ?? new ModelDocument(model, model.isSaved ? "file" : "imported");
  });
  documents = [...new Set([...documents, ...opened])];
  if (opened[0]) showFromStart(opened[0]);
  await tellFailed(failed);
}

async function tellFailed(failed: FailedFile[]): Promise<void> {
  if (failed.length === 0) return;
  const { fileProblems } = texts[language];
  await tell(failed.map(({ fileName, problem }) => `${fileName}: ${fileProblems[problem]}`).join("\n"));
}

let hasOpenRequest = true;

/** Opens double-clicked files as soon as no dialog is open. */
async function openRequestedFiles(): Promise<void> {
  if (!hasOpenRequest || isBusy) return;
  hasOpenRequest = false;
  await exclusively(() => open(openRequested()));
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

/** After a change of the library. */
async function reloadAirfoils(): Promise<void> {
  for (const model of await reloadModels(documents.map(({ id }) => id))) {
    documents.find(({ id }) => id === model.id)?.updateAirfoils(model);
  }
}

function problemOf(error: unknown): string {
  return texts[language].fileProblems[error as FileProblem] ?? String(error);
}

async function showChangedLibrary(): Promise<void> {
  outlines.clear();
  await reloadAirfoils();
  if (airfoilPage.isOpen) void airfoilPage.reload();
  update();
}

const undoNotice = new UndoNotice(() => void exclusively(bringBackDeleted));

async function bringBackDeleted(): Promise<void> {
  try {
    await undoDelete();
  } catch (error) {
    await tell(problemOf(error));
    return;
  }
  await showChangedLibrary();
  await updateOwnFiles();
}

/** Gives false if the model is still not saved. */
async function save(doc: ModelDocument, isCopy = false): Promise<boolean> {
  const t = texts[language];
  const { name, savedName, origin, variants } = doc;
  let mayOverwrite = false;
  for (;;) {
    try {
      const model = await saveModel(doc.id, doc.name, variants, isCopy, mayOverwrite);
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
    const fresh = (await openSamples(savedName)).map((model) => new ModelDocument(model, "sample"));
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
  if (doc.origin === "sample") {
    showModels();
    return;
  }
  if (!(await maySafelyClose([doc]))) return;
  await closeModel(doc.id);
  forget(doc);
}

function forget(doc: ModelDocument): void {
  documents = documents.filter((other) => other !== doc);
  current = documents[0]!;
  showModels();
}

async function deleteCurrentModel(): Promise<void> {
  const doc = current;
  const t = texts[language];
  if (doc.origin === "sample") {
    await tell(t.sampleStays);
    return;
  }
  if (await deleteDocument(doc)) forget(doc);
}

/** Gives false if the model is still there. */
async function deleteDocument(doc: ModelDocument): Promise<boolean> {
  const t = texts[language];
  const question = doc.origin === "file" ? t.askDeleteModel(doc.name, doc.isUnsaved) : t.askDiscardModel(doc.name);
  if ((await ask(question, [t.modelDetails.delete, t.cancel])) !== 0) return false;
  try {
    if (await deleteModel(doc.id)) undoNotice.show(doc.savedName, t);
    return true;
  } catch (error) {
    await tell(problemOf(error));
    return false;
  }
}

async function deleteTarget({ doc, file }: ModelTarget): Promise<void> {
  if (doc) {
    if (await deleteDocument(doc)) forget(doc);
    return;
  }
  const t = texts[language];
  if ((await ask(t.askDeleteModel(file.name, false), [t.modelDetails.delete, t.cancel])) !== 0) return;
  try {
    if (await deleteOwnModel(file.path)) undoNotice.show(file.name, t);
  } catch (error) {
    await tell(problemOf(error));
  }
  await updateOwnFiles();
}

/** Opens the file only for the time of the action. */
async function withDocument({ doc, file }: ModelTarget, action: (doc: ModelDocument) => Promise<unknown>): Promise<void> {
  if (doc) {
    await action(doc);
  } else {
    const { models, failed } = await openOwnModel(file.path);
    await tellFailed(failed);
    if (!models[0]) return;
    await action(new ModelDocument(models[0], "file"));
    await closeModel(models[0].id);
  }
  renderFrame();
  await updateOwnFiles();
}

async function renameTarget(target: ModelTarget): Promise<void> {
  const t = texts[language];
  const { doc, file } = target;
  const before = doc?.name ?? file!.name;
  const name = await askText(t.modelName, before, { cancel: t.cancel, ok: t.rename });
  if (name === undefined || name === before) return;
  const folderOf = (path: string) => path.replace(/[^/\\]*$/, "");
  const isSame = (other: string) => other.toLowerCase() === name.toLowerCase();
  if (file && ownFiles?.some((other) => other.path !== file.path && folderOf(other.path) === folderOf(file.path) && isSame(other.name))) {
    await tell(t.modelNameTaken(name));
    return;
  }
  await withDocument(target, async (doc) => {
    // Other unsaved changes stay unsaved, so the new name waits with them.
    const canSave = !doc.isUnsaved;
    doc.rename(name);
    if (canSave) await save(doc);
  });
}

async function copyTarget(target: ModelTarget): Promise<void> {
  await withDocument(target, async (doc) => {
    try {
      const copy = await copyModel(doc.id, texts[language].modelDetails.copyOf(doc.name), doc.variants);
      await closeModel(copy.id);
    } catch (error) {
      await tell(problemOf(error));
    }
  });
}

/** Mail programs take no file from a link, so the user drags it into the message. */
async function sendModel(): Promise<void> {
  const doc = current;
  const t = texts[language];
  if (doc.isUnsaved || doc.origin !== "file") {
    if ((await ask(t.saveToSend, [t.cancel, t.save])) !== 1 || !(await save(doc))) return;
  }
  if ((await ask(t.sendHint, [t.cancel, t.sendNow])) !== 1) return;
  try {
    await openLink(`mailto:?subject=${encodeURIComponent(doc.name)}`);
    await showModelFile(doc.id);
  } catch (error) {
    await tell(problemOf(error));
  }
}

async function giveFeedback(): Promise<void> {
  const t = texts[language];
  const { hint, kinds, mail, subject, question } = t.feedback;
  const chosen = await ask(hint, [...kinds, mail, t.cancel], "column");
  if (chosen === undefined || chosen > kinds.length) return;
  const about = await loadAbout();
  const form = ISSUE_FORMS[chosen];
  try {
    await openLink(form ? issueLink(form, about) : mailLink(subject(about.version), question, about));
  } catch (error) {
    await tell(problemOf(error));
  }
}

async function importShape(surface: Surface): Promise<void> {
  const doc = current;
  try {
    const imported = await importFromWingDesigner(doc.id, doc.history.variant, surface);
    if (!imported) return;
    const { variant, unknownAirfoils } = imported;
    showView("form");
    change(variant);
    select({ surface, index: 0 });
    if (surface === "horizontalTail") await tell(texts[language].checkTailDistance);
    if (unknownAirfoils.length > 0) await tell(texts[language].airfoilNotTaken(unknownAirfoils.join(", ")));
  } catch (error) {
    await tell(problemOf(error));
  }
}

async function exportShape(surface: Surface): Promise<void> {
  const t = texts[language];
  const { variant } = current.history;
  if (sectionsOf(variant, surface).length === 0) {
    await tell(t.noTail);
    return;
  }
  const part = surfaceName(t, variant, surface);
  try {
    await exportToWingDesigner(variant, surface, `${current.name} ${part}`);
  } catch (error) {
    await tell(problemOf(error));
  }
}

const MAX_SHEETING_MM = 20;

async function saveFullSizePlan(format: PlanFormat, sheeting: string): Promise<void> {
  const t = texts[language];
  const plan = t.reports.fullSize;
  const sheetingMm = sheeting.trim() === "" ? 0 : parseNumber(sheeting);
  if (sheetingMm === undefined || sheetingMm < 0 || sheetingMm > MAX_SHEETING_MM) {
    await tell(plan.invalidSheeting);
    return;
  }
  const { variant } = current.history;
  try {
    await savePlan(current.id, variant, { format, sheetingMm, language, modelName: current.name, fileName: `${current.name} ${plan.fileNames[format]}` });
  } catch (error) {
    await tell(problemOf(error));
  }
}

async function quit(): Promise<void> {
  if (await maySafelyClose(documents)) await closeWindow();
}

function travel(direction: "undo" | "redo"): void {
  if (drawing.isDragging || (isCovered() && !sparBuildPage.isOpen)) return;
  const act = () => current.history[direction]();
  if (sparBuildPage.isOpen) savingSparBuild(act);
  else act();
  renderVariants();
  update();
  inspector.endInput();
  quickDesign.endInput();
  testFlight.endInput();
}

function showView(selected: View): void {
  finishInput();
  // The rough design is about the whole model, the other views are about its parts.
  if ((selected === "design") !== (view === "design")) look.is3d = selected === "design";
  view = selected;
  reportPage.close();
  comparisonPage.close();
  hideSparBuild();
  closeAirfoils();
}

function showLook(is3d: boolean): void {
  finishInput();
  look.is3d = is3d;
  renderFrame();
  render();
}

/** Commands for a model do nothing while the user chooses one. */
function inModel(action: () => void): () => void {
  return () => {
    if (isInModel()) action();
  };
}

/** Commands for the drawing do nothing while another page covers it. */
function inDrawing(action: () => void): () => void {
  return () => {
    if (!isCovered() && view !== "testFlight") action();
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
    tour.translate(language);
  }
  welcome.update(language, settings);
  if (settings.modelTarget !== before.modelTarget && modelsPage.isOpen) void updateOwnFiles();
  if (settings.airfoilFolder !== before.airfoilFolder) {
    outlines.clear();
    await reloadAirfoils();
  }
  renderFrame();
  update();
  if (reportPage.isOpen) void openReports();
  if (comparisonPage.isOpen) void openComparison();
}

/** Line icons for a box of 34 by 26. */
const ICONS: Record<View | "models" | "comparison" | "reports" | "airfoils", string> = {
  comparison: "M4 4H14V22H4ZM20 4H30V22H20ZM4 10H14M20 10H30M4 16H14M20 16H30",
  models: "M5 3H15V11H5ZM19 3H29V11H19ZM5 15H15V23H5ZM19 15H29V23H19Z",
  design: "M3 21L24 3L30 8L10 23H3ZM19 7L25 12",
  form: "M2 8L32 4V13L2 20Z",
  centerOfGravity: "M17 4a9 9 0 1 0 .01 0M17 4V22M8 13H26",
  performance: "M4 2V23H32M7 20C12 2 20 4 31 17",
  testFlight: "M2 6C10 6 10 16 18 14C23 13 25 10 32 11M25 6L32 11L25 16M2 23H32",
  spar: "M8 4H26V9H8ZM8 17H26V22H8ZM14 9V17M20 9V17",
  wingJoiner: "M2 6H13V20H2ZM21 6H32V20H21ZM8 13H26",
  reports: "M10 3H20L25 8V23H10ZM20 3V8H25M14 13H21M14 18H21",
  airfoils: "M3 15C5 7 14 7 31 16C20 17 6 20 3 15Z",
};

function sidebarButton(name: keyof typeof ICONS, label: string, isShown: boolean, action: () => void): HTMLButtonElement {
  const button = element("button", { type: "button", ariaCurrent: isShown ? "page" : "false" });
  button.innerHTML = `<svg viewBox="0 0 34 26" aria-hidden="true"><path d="${ICONS[name]}"/></svg>`;
  button.append(label);
  button.addEventListener("click", action);
  return button;
}

function sidebarSection(title: string, ...buttons: HTMLButtonElement[]): HTMLElement {
  const heading = element("small", { textContent: title, ariaHidden: "true" });
  return element("div", { role: "group", ariaLabel: title }, heading, ...buttons);
}

/** The menu and the tour can open a view that a low window hides in the sidebar. */
function showCurrentInSidebar(): void {
  const current = byId("views").querySelector('[aria-current="page"]');
  if (current?.textContent === shownInSidebar) return;
  shownInSidebar = current?.textContent;
  current?.scrollIntoView({ block: "nearest" });
}

function renderVariants(): void {
  const t = texts[language];
  const variants = byId<HTMLSelectElement>("variants");
  variants.ariaLabel = t.variant;
  variants.replaceChildren(
    ...current.histories.map(({ variant }, i) =>
      element("option", { value: String(i), textContent: variant.name || `${t.variant} ${i + 1}` }),
    ),
  );
  variants.value = String(current.histories.indexOf(current.history));
  variants.title = current.history.variant.description ?? "";
  byId("title").title = current.description || t.renameModel;
  byId("edit-details").title = t.modelDetails.title;
  byId("edit-details").ariaLabel = t.modelDetails.title;
}

/** Builds everything that changes only with the language or the open model. */
function renderFrame(): void {
  const t = texts[language];
  document.documentElement.lang = language;
  if (modelsPage.isOpen) modelsPage.update({ documents, files: ownFiles, folder: settings.modelTarget, t, format });
  byId("sidebar").hidden = welcome.isOpen;
  byId("model-nav").hidden = !isInModel();
  byId("show-models").replaceChildren(sidebarButton("models", t.models, modelsPage.isOpen, () => menuActions["models"]!()));
  byId("show-airfoils").replaceChildren(sidebarButton("airfoils", t.airfoils, airfoilPage.isOpen, () => menuActions["airfoils"]!()));
  byId("save").textContent = t.save;
  const name = byId<HTMLInputElement>("title");
  if (document.activeElement !== name) name.value = current.name;
  name.ariaLabel = t.modelName;
  byId("view-title").textContent = t.viewNames[view];
  byId("view-hint").textContent = view === "design" ? t.quick.firstStep : "";
  byId("drawing").ariaLabel = t.drawing;
  byId("inspector").ariaLabel = t.inputs;
  byId("quick-inputs").ariaLabel = t.inputs;
  byId("flight-inputs").ariaLabel = t.inputs;
  byId("views").ariaLabel = t.views;
  for (const id of ["undo", "redo"] as const) {
    byId(id).title = t[id];
    byId(id).ariaLabel = t[id];
  }

  renderVariants();
  const reports = sidebarButton("reports", t.reports.title, reportPage.isOpen, () => {
    if (!reportPage.isOpen) void openReports();
  });
  reports.id = "show-reports";
  const comparison = sidebarButton("comparison", t.comparison.short, comparisonPage.isOpen, () => menuActions["compareVariants"]!());
  comparison.title = t.comparison.title;
  const viewButtons = (...names: View[]) =>
    names.map((name) => sidebarButton(name, t.viewNames[name], name === view && (!isCovered() || sparBuildPage.isOpen), () => showView(name)));
  byId("views").replaceChildren(
    sidebarSection(t.areas.draft, ...viewButtons("design", "form")),
    sidebarSection(t.areas.flight, ...viewButtons("centerOfGravity", "performance", "testFlight")),
    sidebarSection(t.areas.building, ...viewButtons("spar", "wingJoiner")),
    sidebarSection(t.areas.output, comparison, reports),
  );
  showCurrentInSidebar();

  const isFlight = view === "testFlight";
  byId("drawing").toggleAttribute("hidden", look.is3d || isFlight);
  byId("model-3d").toggleAttribute("hidden", !look.is3d || isFlight);
  for (const id of ["flight", "verdict", "flight-inputs"]) byId(id).toggleAttribute("hidden", !isFlight);
  // The verdict shows what belongs to the values on trial. The results of the model beside it would contradict.
  byId("results").toggleAttribute("hidden", isFlight);
  document.querySelector(".stage-tools")!.toggleAttribute("hidden", isFlight);
  byId("model-3d").ariaLabel = t.model3d;
  byId("model-hint").hidden = !look.is3d || isFlight;
  byId("mode-note").hidden = !isInModel();
  byId("mode-note").textContent = `${t.modelDetails.calculationMode}: ${t.calculationModes[modeOf(current)]}`;
  byId("mode-note").classList.toggle("classic", modeOf(current) === "classic");
  byId("mode-note").title = t.modeHints[modeOf(current)];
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
  const help = currentHelp();
  if (help !== followedHelp) {
    followedHelp = help;
    void followInHelp(help);
  }
  void setMenu(t.menu).catch((error: unknown) => console.error("setMenu failed", error));
}

showTheme(() => settings);
markSystem();

const updateCard = new UpdateCard(settings, (action) =>
  exclusively(async () => {
    if (await maySafelyClose(documents)) await action();
  }),
);
byId("sidebar-end").append(updateCard.reminder);

byId("mode-note").addEventListener("click", () => void exclusively(editModelDetails));
byId("zoom-in").addEventListener("click", () => zoom(ZOOM_STEP));
byId("zoom-out").addEventListener("click", () => zoom(1 / ZOOM_STEP));
byId("zoom-reset").addEventListener("click", () => zoom("reset"));
byId("undo").addEventListener("click", () => travel("undo"));
byId("redo").addEventListener("click", () => travel("redo"));

byId("edit-details").addEventListener("click", () => void exclusively(editModelDetails));
byId("title").addEventListener("blur", renameModel);
byId("title").addEventListener("keydown", (e) => {
  if (e.key === "Escape") byId<HTMLInputElement>("title").value = current.name;
  if (e.key === "Enter" || e.key === "Escape") endRenaming();
});

byId<HTMLSelectElement>("variants").addEventListener("change", (e) => {
  show(current, current.histories[Number((e.target as HTMLSelectElement).value)]);
});

const fileActions = {
  newModel: () =>
    exclusively(async () => {
      await startModel();
      askForName();
    }),
  open: () => exclusively(() => open(openFiles())),
  save: () => exclusively(() => save(current)),
};
byId("save").addEventListener("click", () => void fileActions.save());

async function offerSkill(): Promise<void> {
  // Without an answer, nothing is lost: the settings show the state too.
  if (!(await shouldOfferSkill().catch(() => false))) return;
  const { offerSkill: question, renew } = texts[language].settings.assistants;
  if ((await ask(question, [texts[language].updates.later, renew])) !== 1) return;
  await installSkill().catch(() => tell(texts[language].settings.assistants.failed));
}

const menuActions: Record<string, () => void> = {
  ...fileActions,
  import: () => openWelcome(true),
  welcome: () => openWelcome(false),
  tour: startTour,
  models: () => {
    if (!modelsPage.isOpen) showModels();
  },
  save: inModel(() => void fileActions.save()),
  saveAs: inModel(() => void exclusively(() => save(current, true))),
  print: inModel(() => {
    if (reportPage.isOpen) reportPage.print();
    else void openReports();
  }),
  close: inModel(() => void exclusively(close)),
  send: inModel(() => void exclusively(sendModel)),
  deleteModel: inModel(() => void exclusively(deleteCurrentModel)),
  importWing: inModel(() => void exclusively(() => importShape("wing"))),
  importTail: inModel(() => void exclusively(() => importShape("horizontalTail"))),
  exportWing: inModel(() => void exclusively(() => exportShape("wing"))),
  exportTail: inModel(() => void exclusively(() => exportShape("horizontalTail"))),
  quit: () => void exclusively(quit),
  ...Object.fromEntries(VIEWS.map((name) => [name, inModel(() => showView(name))])),
  undo: () => travel("undo"),
  redo: () => travel("redo"),
  about: () => void showWindow("about", texts[language].menu.about),
  checkForUpdates: () => void updateCard.check(),
  settings: openSettings,
  theme: toggleTheme,
  airfoils: () => {
    if (airfoilPage.isOpen) return;
    if (isInModel()) openAirfoils();
    else showAirfoilLibrary();
  },
  zoomIn: inDrawing(() => zoom(ZOOM_STEP)),
  zoomOut: inDrawing(() => zoom(1 / ZOOM_STEP)),
  zoomReset: inDrawing(() => zoom("reset")),
  help: () => openHelp(currentHelp()),
  firstSteps: () => openHelp("first-steps"),
  website: () => void openLink(WEBSITE),
  support: () => void exclusively(giveFeedback),
  modelDetails: inModel(() => void exclusively(editModelDetails)),
  compareVariants: inModel(() => {
    if (!comparisonPage.isOpen) void openComparison();
  }),
  insertBreak: inDrawing(insertBreakInWidestPanel),
  deleteBreak: inDrawing(deleteBreak),
};
void onCloseRequested(() => void exclusively(quit));
void onMenu((id) => menuActions[id]?.());
void onSettings((changed) => void applySettings(changed));
void onOpenRequested(() => {
  hasOpenRequest = true;
  void openRequestedFiles();
});

window.addEventListener("focus", () => void showOutsideChanges());
window.setInterval(() => {
  if (document.visibilityState === "visible") void showOutsideChanges();
}, OUTSIDE_CHANGES_INTERVAL_MS);

welcome.update(language, settings);
if (settings.isWelcomed) showModels();
else openWelcome(false);
void openRequestedFiles();
void offerSkill();
