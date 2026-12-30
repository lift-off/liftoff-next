import type { Language } from "../../desktop/ui/texts.ts";
import { welcomeTexts } from "../../desktop/ui/welcometexts.ts";
import type { WelcomeTexts } from "../../desktop/ui/welcometexts.ts";

const { de, en } = welcomeTexts;

/** The welcome page without the parts that are about a mouse or a computer. */
export const touchTexts: Record<Language, WelcomeTexts> = {
  de: {
    ...de,
    locate: {
      ...de.locate,
      elsewhere: "Das alte Liftoff läuft nur unter Windows. Kopiere deine Modelle dort zum Beispiel in iCloud Drive oder auf einen USB-Stick und wähle hier den kopierten Ordner.",
    },
    compare: {
      ...de.compare,
      later: "Das gilt für die übernommenen Modelle. Du kannst es später bei jedem Modell einzeln ändern: Tippe im Menü «…» auf «Modell und Varianten…».",
    },
  },
  en: {
    ...en,
    locate: {
      ...en.locate,
      elsewhere: "The old Liftoff only runs on Windows. Copy your models there, for example to iCloud Drive or a USB stick, and choose the copied folder here.",
    },
    compare: {
      ...en.compare,
      later: "This applies to the models you brought over. You can change it later for each model: tap “Model and Variants…” in the menu “…”.",
    },
    places: {
      ...en.places,
      rows: en.places.rows.map(([before, now]) => [before!, now === "Quick design" ? "Design" : now!]),
    },
  },
};

/** The app has no Tauri. */
export const touchAbout: Record<Language, { libraries: string }> = {
  de: { libraries: "UniFFI als Brücke zu Swift und viele Helfer" },
  en: { libraries: "UniFFI as the bridge to Swift and many helpers" },
};

/** As the app Files names the folder of the app. */
export function modelFolder(language: Language): string {
  const device = navigator.userAgent.includes("iPad") ? "iPad" : "iPhone";
  return language === "de" ? `«Dateien», Auf meinem ${device}, Liftoff` : `“Files”, On My ${device}, Liftoff`;
}
