import { helpTarget, onHelp } from "./backend.ts";
import type { HelpTarget } from "./help.ts";
import { HelpView } from "./helpview.ts";
import { runSmallWindow } from "./smallwindow.ts";

let view: HelpView | undefined;
let first: HelpTarget | undefined;

// Listens before it asks, so that no request gets lost while the window opens.
await onHelp(({ target, isFollowing }) => {
  if (!view) first = target;
  else if (isFollowing) view.follow(target);
  else view.open(target);
});
const asked = await helpTarget();
await runSmallWindow((_, t, language) => {
  document.title = t.help.title;
  if (view) {
    view.translate(language, t);
    return;
  }
  view = new HelpView(document.body, language, t);
  view.open(first ?? asked);
});
