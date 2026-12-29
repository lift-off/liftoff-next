// First, because the other modules use it when they load.
import { askApp } from "./appbackend.ts";
import { chooseOldLiftoff, copyOldLiftoff, findOldAirfoils } from "../../desktop/ui/backend.ts";
import type { FileProblem } from "../../desktop/ui/backend.ts";
import { ask } from "../../desktop/ui/dom.ts";
import { texts } from "../../desktop/ui/texts.ts";
import { Welcome } from "../../desktop/ui/welcome.ts";
import { formatFor, onShow, tellApp } from "./page.ts";
import type { Options, Results } from "./page.ts";
import { touchTexts } from "./touchtexts.ts";

/** As the app Files names the folder of the app. */
const FOLDER = {
  de: (device: string) => `«Dateien», Auf meinem ${device}, Liftoff`,
  en: (device: string) => `“Files”, On My ${device}, Liftoff`,
};

let options: Options | undefined;
let welcome: Welcome | undefined;

/** `results` has the model for the picture. */
function newWelcome(results: string): Welcome {
  const { variants, shown }: Results = JSON.parse(results);
  return new Welcome(
    document.querySelector<HTMLElement>("#welcome")!,
    variants[shown]!.variant,
    {
      create: () => tellApp("create"),
      sample: () => tellApp("sample"),
      finish: () => tellApp("finish"),
      closed: () => {},
      chooseTarget: () => {},
      chooseMode: (isClassic) => void chooseMode(isClassic),
      // An app cannot look into the folders of others.
      find: async () => null,
      choose: chooseOldLiftoff,
      findAirfoils: findOldAirfoils,
      copy,
      format: (value, decimals, minDecimals) => formatFor(options!.locale)(value, decimals, minDecimals),
    },
    touchTexts,
  );
}

async function copy(models: number[], withAirfoils: boolean, ownVersion: string) {
  const t = texts[options!.language];
  try {
    const copied = await copyOldLiftoff(models, withAirfoils, ownVersion);
    const failed = copied.failed.map(({ fileName, problem }) => `${fileName}: ${t.fileProblems[problem]}`);
    if (failed.length > 0) await ask(failed.join("\n"), [t.ok]);
    return copied;
  } catch (error) {
    await tellProblem(error);
    return undefined;
  }
}

async function chooseMode(isClassic: boolean): Promise<void> {
  const newMode = options!.calculationMode === "modern" ? null : "modern";
  await askApp("set_mode_of_copies", { mode: isClassic ? "classic" : newMode }).catch(tellProblem);
}

async function tellProblem(error: unknown): Promise<void> {
  const t = texts[options!.language];
  await ask(t.fileProblems[error as FileProblem] ?? String(error), [t.ok]);
}

onShow((shown, _, results) => {
  options = shown;
  const { language, calculationMode } = shown;
  // Later only the colors change.
  if (welcome) return;
  welcome = newWelcome(results);
  const device = navigator.userAgent.includes("iPad") ? "iPad" : "iPhone";
  welcome.update(language, { calculationMode, modelTarget: FOLDER[language](device) });
  welcome.open(shown.subject === "import");
});
