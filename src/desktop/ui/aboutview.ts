import { openLink } from "./backend.ts";
import type { About } from "./backend.ts";
import { element } from "./dom.ts";
import { parseLibraries } from "./libraries.ts";
import type { Library } from "./libraries.ts";
import type { Texts } from "./texts.ts";

const WEBSITE = "https://www.idev.ch";
const PROJECT = "https://github.com/lift-off/liftoff-next";
const AUTHOR = "https://marcduerst.com";
const LICENSE = "https://www.apache.org/licenses/LICENSE-2.0";

type Tab = "software" | "people";
let tab: Tab = "software";
let openCard: string | undefined;

function link(textContent: string, url: string, className = "link"): HTMLButtonElement {
  const button = element("button", { type: "button", className, textContent, title: url });
  button.addEventListener("click", () => void openLink(url));
  return button;
}

const shortUrl = (url: string) => url.replace("https://", "");

function licenseText(textContent: string): HTMLElement {
  return element("pre", { textContent, tabIndex: 0 });
}

/** A row that opens to show more. Only one card is open at a time. */
function card(name: string, purpose: string, license: string, content: () => HTMLElement[]): HTMLElement {
  const details = element(
    "details",
    { className: "card", open: openCard === name },
    element(
      "summary",
      {},
      element("span", {}, element("b", { textContent: name }), element("small", { textContent: purpose })),
      element("span", { className: "chip", textContent: license }),
    ),
  );
  const fill = () => {
    if (details.childElementCount === 1) details.append(element("div", {}, ...content()));
  };
  if (details.open) fill();
  details.addEventListener("toggle", () => {
    if (!details.open) {
      if (openCard === name) openCard = undefined;
      return;
    }
    openCard = name;
    fill();
    for (const other of details.parentElement!.querySelectorAll("details.card")) {
      if (other !== details) (other as HTMLDetailsElement).open = false;
    }
    details.scrollIntoView({ block: "nearest" });
  });
  return details;
}

function libraryRow({ name, version, license, url, texts }: Library): HTMLElement {
  const row = element(
    "details",
    { className: "library" },
    element("summary", {}, element("span", {}, name, " ", element("small", { textContent: version })), element("small", { textContent: license })),
  );
  row.addEventListener("toggle", () => {
    if (row.open && row.childElementCount === 1) row.append(link(shortUrl(url), url), ...texts.map(licenseText));
  });
  return row;
}

function libraryList(libraries: Library[], t: Texts): HTMLElement[] {
  const search = element("input", { type: "search", placeholder: t.about.search, ariaLabel: t.about.search });
  const list = element("div", { className: "library-list" });
  const show = () => {
    const text = search.value.trim().toLowerCase();
    const found = libraries.filter(({ name, license }) => `${name} ${license}`.toLowerCase().includes(text));
    list.replaceChildren(...(found.length > 0 ? found.map(libraryRow) : [element("p", { textContent: t.about.nothingFound })]));
  };
  search.addEventListener("input", show);
  // Escape clears the search first and closes the window only then.
  search.addEventListener("keydown", (e) => {
    if (e.key !== "Escape" || search.value === "") return;
    e.preventDefault();
    e.stopPropagation();
    search.value = "";
    show();
  });
  show();
  return [search, list];
}

function software(libraries: Library[], neuralFoilLicense: string, t: Texts): HTMLElement {
  const { cards } = t.about;
  const paragraph = (textContent: string) => element("p", { textContent });
  return element(
    "section",
    {},
    element("p", { className: "lead", textContent: t.about.contains }),
    card("NeuralFoil", cards.neuralFoil, "MIT", () => [
      link("github.com/peterdsharpe/NeuralFoil", "https://github.com/peterdsharpe/NeuralFoil"),
      licenseText(neuralFoilLicense),
    ]),
    card(cards.jxName, cards.jx, "CC BY-SA 4.0", () => [
      paragraph(cards.jxDetails),
      link("github.com/jxjo/Airfoils", "https://github.com/jxjo/Airfoils"),
      link("creativecommons.org/licenses/by-sa/4.0", "https://creativecommons.org/licenses/by-sa/4.0/"),
    ]),
    card(cards.drelaName, cards.drela, cards.drelaLicense, () => [
      paragraph(cards.drelaDetails),
      link("charlesriverrc.org", "https://charlesriverrc.org/articles/on-line-plans/mark-drela-designs/drela-airfoil-shop/"),
    ]),
    card(cards.oldName, cards.old, cards.oldLicense, () => [paragraph(cards.oldDetails)]),
    card(cards.librariesName(libraries.length), cards.libraries, cards.librariesLicense, () => libraryList(libraries, t)),
  );
}

function people(t: Texts): HTMLElement {
  return element(
    "section",
    {},
    element("p", { className: "lead", textContent: t.about.origin }),
    element(
      "dl",
      {},
      ...t.about.people.flatMap(([name, role]) => [element("dt", { textContent: name }), element("dd", { textContent: role })]),
    ),
  );
}

/** What Liftoff is, who made it and what it contains. The app for iPhone and iPad shows it, too. */
export function aboutView(page: HTMLElement, { version, isBeta, neuralFoilLicense, libraries: libraryText }: About): (t: Texts) => void {
  const libraries = parseLibraries(libraryText);
  const render = (t: Texts) => {
    const scrollTop = page.scrollTop;
    const tabs = (["software", "people"] as const).map((name) => {
      const button = element("button", { type: "button", textContent: t.about.tabs[name], ariaPressed: String(name === tab) });
      button.addEventListener("click", () => {
        tab = name;
        render(t);
      });
      return button;
    });
    page.replaceChildren(
      element(
        "header",
        {},
        element("img", { src: "icon.svg", alt: "" }),
        element("h1", { textContent: "Liftoff" }),
        element("p", { className: "slogan", textContent: t.about.slogan }),
        element("span", { className: "caption", textContent: "Version" }),
        element("span", { className: "version", textContent: version }),
        ...(isBeta ? [element("span", { className: "chip", textContent: t.about.beta })] : []),
      ),
      element("div", { className: "actions" }, link(t.about.website, WEBSITE, "capsule primary"), link("GitHub", PROJECT, "capsule")),
      element("div", { className: "segments", role: "group" }, ...tabs),
      tab === "software" ? software(libraries, neuralFoilLicense, t) : people(t),
      element(
        "footer",
        {},
        link(t.about.madeBy, AUTHOR, "quiet"),
        element("span", {}, "© 2026 Marc Dürst · ", link(t.about.license, LICENSE)),
      ),
    );
    page.scrollTop = scrollTop;
  };
  return render;
}
