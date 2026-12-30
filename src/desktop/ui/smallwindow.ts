import { closeSmallWindow, loadSettings, onSettings, revealSmallWindow } from "./backend.ts";
import type { Settings } from "./backend.ts";
import { languageOf, markSystem, showTheme } from "./preferences.ts";
import { texts } from "./texts.ts";
import type { Language, Texts } from "./texts.ts";

/** Keeps a small window up to date and shows it as soon as it has its content. */
export async function runSmallWindow(render: (settings: Settings, t: Texts, language: Language) => void): Promise<void> {
  let settings = await loadSettings();
  const update = () => {
    const language = languageOf(settings);
    document.documentElement.lang = language;
    showTheme(() => settings);
    render(settings, texts[language], language);
  };
  markSystem();
  update();
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") void closeSmallWindow();
  });
  void onSettings((changed) => {
    settings = changed;
    update();
  });
  await revealSmallWindow();
}
