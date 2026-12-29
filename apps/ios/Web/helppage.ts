import type { HelpTarget } from "../../desktop/ui/help.ts";
import { HelpView } from "../../desktop/ui/helpview.ts";
import { onShow } from "./page.ts";

let view: HelpView | undefined;
let subject: string | undefined;

onShow((options, t) => {
  view ??= new HelpView(document.body, options.language, t);
  if (options.subject !== subject) view.open(options.subject as HelpTarget);
  subject = options.subject;
});
