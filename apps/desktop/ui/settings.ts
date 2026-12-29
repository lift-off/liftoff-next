import {
  changePreferences,
  chooseFolder,
  connectAssistant,
  disconnectAssistant,
  installSkill,
  loadAssistants,
  removeSkill,
  resetFolder,
  setAutomaticUpdates,
  shareWithMobile,
  showAirfoilFolder,
} from "./backend.ts";
import type { AssistantsView, FileProblem, Preferences, Settings } from "./backend.ts";
import { byId, element } from "./dom.ts";
import { runSmallWindow } from "./smallwindow.ts";
import type { Texts } from "./texts.ts";

const TABS = ["general", "calculation", "storage", "assistants"] as const;
type Tab = (typeof TABS)[number];

const ICONS: Record<Tab, string> = {
  general: "M3 6H9M15 6H19M3 16H7M13 16H19M9 6A3 3 0 0 0 15 6A3 3 0 0 0 9 6M7 16A3 3 0 0 0 13 16A3 3 0 0 0 7 16",
  calculation: "M5 2.5H17V19.5H5ZM8 6H14M8 10.5H8.01M11 10.5H11.01M14 10.5H14.01M8 15H8.01M11 15H11.01M14 15H14.01",
  storage: "M2.5 17.5V4.5H8.5L10.5 7H19.5V17.5Z",
  assistants: "M9 4C9.6 8.6 11.4 10.4 16 11C11.4 11.6 9.6 13.4 9 18C8.4 13.4 6.6 11.6 2 11C6.6 10.4 8.4 8.6 9 4ZM17 2.5V7.5M14.5 5H19.5M17 15V19M15 17H19",
};
const SVG = "http://www.w3.org/2000/svg";

let tab: Tab = "general";
let settings: Settings;
let t: Texts;
/** Of the last change. */
let problem: FileProblem | undefined;
/** Missing until the page of the assistants was open. */
let assistantsView: AssistantsView | undefined;
/** An assistant can take a moment. */
let isBusy = false;

async function run(action: Promise<void>): Promise<void> {
  try {
    await action;
    problem = undefined;
  } catch (error) {
    problem = error as FileProblem;
  }
  render();
}

function change(changed: Partial<Preferences>): void {
  const { language, theme, calculationMode } = settings;
  void run(changePreferences({ language, theme, calculationMode, ...changed }));
}

function icon(path: string): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 22 22");
  svg.setAttribute("aria-hidden", "true");
  const shape = document.createElementNS(SVG, "path");
  shape.setAttribute("d", path);
  svg.append(shape);
  return svg;
}

function group(...children: HTMLElement[]): HTMLElement {
  return element("div", { className: "group" }, ...children);
}

function footnote(textContent: string): HTMLElement {
  return element("p", { className: "footnote", textContent });
}

/** A choice of a few values, with the name on the left. */
function choice<T extends string | null>(name: string, options: [T, string][], selected: T, select: (value: T) => void): HTMLElement {
  const buttons = options.map(([value, textContent]) => {
    const button = element("button", { type: "button", textContent, ariaPressed: String(value === selected) });
    button.addEventListener("click", () => select(value));
    return button;
  });
  return element("div", { className: "setting" }, element("span", { textContent: name }), element("div", { className: "segments", role: "group", ariaLabel: name }, ...buttons));
}

function general(): HTMLElement[] {
  const s = t.settings;
  return [
    group(
      choice(s.language, [[null, s.automatic], ["de", "Deutsch"], ["en", "English"]], settings.language, (language) => change({ language })),
      choice(s.theme, [[null, s.automatic], ["paper", s.light], ["blueprint", s.dark]], settings.theme, (theme) => change({ theme })),
    ),
    footnote(s.generalNote),
    automaticUpdates(),
    footnote(s.updatesNote),
  ];
}

function automaticUpdates(): HTMLElement {
  const input = element("input", { type: "checkbox", checked: settings.automaticUpdates });
  input.addEventListener("change", () => void run(setAutomaticUpdates(input.checked)));
  return group(element("label", { className: "setting" }, element("span", { textContent: t.settings.automaticUpdates }), input));
}

function calculation(): HTMLElement[] {
  const s = t.settings;
  const modes = (["modern", "classic"] as const).map((mode) => {
    const input = element("input", { type: "radio", name: "mode", checked: settings.calculationMode === mode });
    input.addEventListener("change", () => change({ calculationMode: mode }));
    const [name, explanation] = s.modes[mode];
    return element("label", { className: "mode" }, input, element("span", {}, element("b", { textContent: name! }), element("small", { textContent: explanation! })));
  });
  return [group(...modes), footnote(s.modeNote)];
}

function button(textContent: string, action: () => Promise<void>): HTMLButtonElement {
  const node = element("button", { type: "button", textContent, disabled: isBusy });
  node.addEventListener("click", () => void run(action()));
  return node;
}

function storage(): HTMLElement[] {
  const s = t.settings;
  const { modelFolder, airfoilFolder, isDefaultAirfoilFolder } = settings;
  const folder = (name: string, place: string, explanation: string, buttons: HTMLElement[]) =>
    element(
      "div",
      { className: "folder" },
      element("b", { textContent: name }),
      element("span", { className: "path", textContent: place, title: place }),
      element("small", { textContent: explanation }),
      element("div", {}, ...buttons),
    );
  const share = element("div", { className: "folder" }, element("b", { textContent: s.mobile }), element("small", { textContent: s.mobileNote }), element("div", {}, button(s.share, shareWithMobile)));
  return [
    ...(settings.canShareWithMobile ? [group(share)] : []),
    group(
      folder(s.models, modelFolder ?? s.noModelFolder, s.modelsNote, [
        button(s.choose, () => chooseFolder("models")),
        ...(modelFolder === null ? [] : [button(s.reset, () => resetFolder("models"))]),
      ]),
      folder(s.airfoils, airfoilFolder, s.airfoilsNote, [
        button(s.choose, () => chooseFolder("airfoils")),
        button(s.show, showAirfoilFolder),
        ...(isDefaultAirfoilFolder ? [] : [button(s.reset, () => resetFolder("airfoils"))]),
      ]),
    ),
    footnote(s.storageNote),
  ];
}

async function changeAssistants(change: () => Promise<void>): Promise<void> {
  isBusy = true;
  render();
  try {
    await change();
  } finally {
    isBusy = false;
    assistantsView = await loadAssistants();
  }
}

function assistants(): HTMLElement[] {
  if (!assistantsView) return [];
  const s = t.settings.assistants;
  const { canConnect, skill } = assistantsView;
  const row = (name: string, state: string, buttons: HTMLElement[]) =>
    element("div", { className: "setting assistant" }, element("span", {}, element("b", { textContent: name }), element("small", { textContent: state })), element("div", {}, ...buttons));
  // Few people still have it, and nobody should install it because of Liftoff.
  const shown = assistantsView.assistants.filter(({ assistant, connection }) => assistant !== "geminiCli" || connection !== "notFound");
  const rows = shown.map(({ assistant, connection }) => {
    const connect = (label: string) => button(label, () => changeAssistants(() => connectAssistant(assistant)));
    const isConnected = connection === "connected" || connection === "outdated";
    return row(s.names[assistant], s.connections[connection], [
      ...(canConnect && connection === "notConnected" ? [connect(s.connect)] : []),
      ...(canConnect && connection === "outdated" ? [connect(s.renew)] : []),
      ...(isConnected ? [button(s.remove, () => changeAssistants(() => disconnectAssistant(assistant)))] : []),
    ]);
  });
  const install = (label: string) => button(label, () => changeAssistants(installSkill));
  const skillRow = row(s.skill, s.skillStates[skill], [
    ...(skill === "notInstalled" ? [install(s.install)] : []),
    ...(skill === "outdated" ? [install(s.renew)] : []),
    ...(skill === "installed" || skill === "outdated" ? [button(s.remove, () => changeAssistants(removeSkill))] : []),
  ]);
  return [group(...rows), footnote(canConnect ? s.note : s.notInstalled), group(skillRow), footnote(s.skillNote), footnote(s.skillUse)];
}

const PAGES: Record<Tab, () => HTMLElement[]> = { general, calculation, storage, assistants };

function render(): void {
  const focused = document.activeElement;
  const place = focused ? [...document.querySelectorAll("button, input")].indexOf(focused) : -1;
  byId("title").textContent = t.settings.title;
  byId("tabs").replaceChildren(
    ...TABS.map((name) => {
      const button = element("button", { type: "button", role: "tab", ariaSelected: String(name === tab) }, icon(ICONS[name]), t.settings.tabs[name]);
      button.addEventListener("click", () => {
        tab = name;
        problem = undefined;
        render();
        if (name === "assistants") void run(loadAssistants().then((view) => void (assistantsView = view)));
      });
      return button;
    }),
  );
  const failure = problem && element("p", { className: "problem", role: "alert", textContent: tab === "assistants" ? t.settings.assistants.failed : t.settings.failed });
  byId("page").replaceChildren(...PAGES[tab](), ...(failure ? [failure] : []));
  // The keyboard stays where it was, because the page is built again after each change.
  document.querySelectorAll<HTMLElement>("button, input")[place]?.focus({ preventScroll: true });
}

await runSmallWindow((changed, changedTexts) => {
  settings = changed;
  t = changedTexts;
  render();
});
