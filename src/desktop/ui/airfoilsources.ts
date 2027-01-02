import { openLink } from "./backend.ts";
import { element } from "./dom.ts";
import { openHelp } from "./help.ts";
import type { Texts } from "./texts.ts";

/** Pages of the authors. Liftoff has no permission to ship these airfoils. */
const SOURCES: Record<keyof Texts["airfoilSources"]["sources"], string> = {
  drela: "https://charlesriverrc.org/articles/on-line-plans/mark-drela-designs/drela-airfoil-shop/",
  hq: "https://www.hq-modellflug.de/hq-profile.htm",
  uiuc: "https://m-selig.ae.illinois.edu/ads/coord_database.html",
};

/** Shows where to find more airfoils and how to bring them into Liftoff. */
export function showAirfoilSources(t: Texts, importFiles: () => void): void {
  const texts = t.airfoilSources;
  const dialog = element("dialog", { className: "airfoil-sources", ariaLabel: texts.title });
  const button = (textContent: string, action: () => void) => {
    const node = element("button", { type: "button", textContent });
    node.addEventListener("click", action);
    return node;
  };
  const sources = Object.entries(SOURCES).map(([source, url]) => {
    const { name, author, use } = texts.sources[source as keyof typeof SOURCES];
    const link = button(name, () => void openLink(url));
    link.className = "link";
    link.title = url;
    return element("li", {}, link, element("small", { textContent: author }), element("span", { textContent: use }));
  });
  const help = button(t.help.more, () => {
    dialog.close();
    openHelp("airfoils#more");
  });
  help.className = "link";
  const choose = button(t.importFiles, () => {
    dialog.close();
    importFiles();
  });
  choose.className = "primary";
  const close = button(texts.close, () => dialog.close());
  const title = element("h2", { textContent: texts.title, tabIndex: -1 });
  dialog.append(
    title,
    element("p", { textContent: texts.intro }),
    element("ul", {}, ...sources),
    element("h3", { textContent: texts.howTo }),
    element("ol", {}, ...texts.steps.map((textContent) => element("li", { textContent }))),
    help,
    element("div", { className: "buttons" }, close, choose),
  );
  dialog.addEventListener("close", () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();
  // A button further down would scroll the dialog on a phone.
  title.focus();
}
