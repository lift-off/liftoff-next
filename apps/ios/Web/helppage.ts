import { HELP_PAGES } from "../../desktop/ui/help.ts";
import type { HelpTarget } from "../../desktop/ui/help.ts";
import { HelpView } from "../../desktop/ui/helpview.ts";
import { onShow } from "./page.ts";

/** iPhone and iPad have no command line. */
const PAGES = HELP_PAGES.filter((page) => page !== "command-line");

let view: HelpView | undefined;
let subject: string | undefined;

onShow((options, t) => {
  view ??= new HelpView(document.body, options.language, t, PAGES);
  if (options.subject !== subject) view.open(options.subject as HelpTarget);
  subject = options.subject;
});
