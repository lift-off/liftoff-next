import { newLook } from "../../desktop/ui/modelview.ts";
import { REPORTS, reportSheets } from "../../desktop/ui/sheets.ts";
import type { Report } from "../../desktop/ui/sheets.ts";
import { formatFor, onShow } from "./page.ts";
import type { Results } from "./page.ts";

const sheets = document.querySelector<HTMLElement>(".sheets")!;
const look = newLook(false);
let shownSubject: string | undefined;

onShow((options, t, json) => {
  const { variants, shown, rootOutline }: Results = JSON.parse(json);
  look.is3d = options.is3d;
  const input = {
    modelName: options.modelName,
    ...variants[shown]!,
    variants,
    rootOutline: rootOutline ?? undefined,
    look,
    calculationMode: options.calculationMode,
    date: new Date().toLocaleDateString(options.locale, { dateStyle: "medium" }),
    t,
    format: formatFor(options.locale),
  };
  const reports = options.subject === "all" ? REPORTS : [options.subject as Report];
  sheets.replaceChildren(...reports.flatMap((report) => reportSheets(report, input)));
  if (options.subject !== shownSubject) window.scrollTo(0, 0);
  shownSubject = options.subject;
});
