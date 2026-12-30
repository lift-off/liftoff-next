// First, because the other modules use it when they load.
import { askApp } from "./appbackend.ts";
import { AirfoilPage } from "../../desktop/ui/airfoils.ts";
import type { AirfoilPageState, AirfoilPlace } from "../../desktop/ui/airfoils.ts";
import { ask } from "../../desktop/ui/dom.ts";
import { onOpenHelp } from "../../desktop/ui/help.ts";
import { OwnAirfoils } from "../../desktop/ui/ownairfoils.ts";
import { sectionName, texts } from "../../desktop/ui/texts.ts";
import type { FileProblem } from "../../desktop/ui/backend.ts";
import type { Texts } from "../../desktop/ui/texts.ts";
import { UndoNotice } from "../../desktop/ui/undonotice.ts";
import { formatFor, onShow, tellApp } from "./page.ts";
import type { Options } from "./page.ts";

/** From `AirfoilPlace` in the Swift code. */
interface Place extends Omit<AirfoilPlace, "section"> {
  /** Index of the wing section. */
  index: number;
  sectionCount: number;
}

/** The app knows only one model, so its number says nothing. */
const MODEL = 1;
/** iPhone and iPad have no trash for airfoils. */
const DELETED = { de: (name: string) => `«${name}» ist gelöscht.`, en: (name: string) => `"${name}" is deleted.` };
const EXPORT_FORMATS = { "Selig (.dat)": "dat", "Liftoff Classic (.koo)": "koo" };

let options: Options | undefined;
const look = () => ({ t: texts[options!.language], format: formatFor(options!.locale) });

const root = document.querySelector<HTMLElement>("#airfoils")!;
// Before the page itself, where Enter would take the first airfoil. Here it only ends the search.
root.addEventListener(
  "keydown",
  (e) => {
    if (e.key !== "Enter" || !(e.target instanceof HTMLInputElement)) return;
    e.stopPropagation();
    e.target.blur();
  },
  { capture: true },
);
// The input stays active until the click. Otherwise the layout changes under the finger, and the click gets lost.
root.addEventListener("mousedown", (e) => {
  if (e.target instanceof Element && e.target.closest("button")) e.preventDefault();
});
// A phone shows the airfoil again when the input is no longer active.
root.addEventListener("click", ({ target }) => {
  if (target instanceof Element && target.closest(".airfoil-list button")) endInput();
});

function endInput(): void {
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
}

const page = new AirfoilPage(root, {
  choose: (airfoil) => tellApp(`choose:${airfoil ?? ""}`),
  close: () => {},
  create: () => void own.create(),
  edit: (name, isCopy) => void own.edit(name, isCopy),
  export: (name) => void exportAirfoil(name),
  delete: (name) => void own.delete(name),
  importAirfoils: (fromFolder) => void own.import(fromFolder),
  polarsAdded: () => {},
});
const own = new OwnAirfoils(page, {
  model: () => MODEL,
  look,
  usersOf: () => [MODEL],
  changed: async () => {},
  deleted: (airfoil) => undoNotice.show(airfoil, { ...look().t, deleted: DELETED[options!.language] }),
});
const undoNotice = new UndoNotice(() => void bringBackDeleted());

async function bringBackDeleted(): Promise<void> {
  await askApp("undo_delete").catch(tellProblem);
  await page.reload();
}

async function exportAirfoil(name: string): Promise<void> {
  const { t } = look();
  const formats = Object.entries(EXPORT_FORMATS);
  const answer = await ask(t.airfoilEditor.exportHint, [...formats.map(([label]) => label), t.cancel], "column");
  const format = answer === undefined ? undefined : formats[answer];
  if (format) await askApp("export_airfoil", { name, extension: format[1] }).catch(tellProblem);
}

async function tellProblem(error: unknown): Promise<void> {
  const { t } = look();
  await ask(t.fileProblems[error as FileProblem] ?? String(error), [t.ok]);
}

onOpenHelp((target) => tellApp(`help:${target}`));

/** Without a place, the page shows only the library. */
function modelOf({ modelName }: Options, t: Texts, shownPlace: Place | null): AirfoilPageState["model"] {
  if (!shownPlace) return undefined;
  const { index, sectionCount, ...place } = shownPlace;
  // The app knows the variants.
  return { id: MODEL, name: modelName, variants: [], place: { ...place, section: sectionName(t, sectionCount, index) } };
}

onShow((shown, t, json) => {
  const isFirst = options === undefined;
  options = shown;
  // Later only the colors change.
  if (!isFirst) return;
  page.open({ model: modelOf(shown, t, JSON.parse(json)), ...look() });
  // The page starts with the search, but iOS shows no keyboard before the first tap.
  endInput();
});
