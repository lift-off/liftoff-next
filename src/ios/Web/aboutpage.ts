import "./appbackend.ts";
import { aboutView } from "../../desktop/ui/aboutview.ts";
import { loadAbout } from "../../desktop/ui/backend.ts";
import type { Texts } from "../../desktop/ui/texts.ts";
import { onShow } from "./page.ts";
import { touchAbout } from "./touchtexts.ts";

const view = loadAbout().then((about) => aboutView(document.querySelector<HTMLElement>("#page")!, about));

onShow(({ language }, t) => {
  const { about } = t;
  const texts: Texts = { ...t, about: { ...about, cards: { ...about.cards, libraries: touchAbout[language].libraries } } };
  void view.then((render) => render(texts));
});
