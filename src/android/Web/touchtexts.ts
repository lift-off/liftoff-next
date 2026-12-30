import type { Language } from "../../desktop/ui/texts.ts";
import { welcomeTexts } from "../../desktop/ui/welcometexts.ts";
import type { WelcomeTexts } from "../../desktop/ui/welcometexts.ts";

// It takes the place of `src/ios/Web/touchtexts.ts`.

const { de, en } = welcomeTexts;

/** The welcome page without the parts that are about a mouse or a computer. */
export const touchTexts: Record<Language, WelcomeTexts> = {
  de: {
    ...de,
    locate: {
      ...de.locate,
      elsewhere: "Das alte Liftoff läuft nur unter Windows. Kopiere deine Modelle zum Beispiel mit einem USB-Kabel oder USB-Stick auf dieses Gerät und wähle hier den kopierten Ordner.",
    },
    compare: {
      ...de.compare,
      later: "Das gilt für die übernommenen Modelle. Du kannst es später bei jedem Modell einzeln ändern: Tippe im Menü «⋮» auf «Modell und Varianten…».",
    },
  },
  en: {
    ...en,
    locate: {
      ...en.locate,
      elsewhere: "The old Liftoff only runs on Windows. Copy your models to this device, for example with a USB cable or a USB stick, and choose the copied folder here.",
    },
    compare: {
      ...en.compare,
      later: "This applies to the models you brought over. You can change it later for each model: tap “Model and Variants…” in the menu “⋮”.",
    },
    places: {
      ...en.places,
      rows: en.places.rows.map(([before, now]) => [before!, now === "Quick design" ? "Design" : now!]),
    },
  },
};

/** The app has no Tauri. */
export const touchAbout: Record<Language, { libraries: string }> = {
  de: { libraries: "Jetpack Compose, UniFFI als Brücke zu Kotlin und viele Helfer" },
  en: { libraries: "Jetpack Compose, UniFFI as the bridge to Kotlin and many helpers" },
};

export function modelFolder(language: Language): string {
  return language === "de" ? "«Meine Modelle»" : "“My Models”";
}
