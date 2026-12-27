import type { Language } from "./texts.ts";

const de = {
  step: (n: number, count: number) => `Schritt ${n} von ${count}`,
  searching: "Liftoff sucht Modelle aus der alten Version…",
  /** Marks the name of a changed airfoil: "RG 15 (eigene Version)". */
  ownVersion: "eigene Version",
  next: "Weiter",
  back: "Zurück",
  newcomer: {
    title: "Willkommen bei Liftoff",
    text: "Entwirf ein Segelflugmodell und sieh sofort, wo der Schwerpunkt liegt und wie gut es gleitet.",
    create: "Erstes Modell anlegen",
    createHint: "Du beginnst mit Spannweite und Gewicht. Den Rest schlägt Liftoff vor.",
    sample: "Ein Beispiel ansehen",
    sampleHint: "Die Quasar E ist fertig gerechnet. Du kannst nichts kaputt machen.",
    skip: "Ohne Rundgang starten",
    old: "Ich habe Modelle aus dem alten Liftoff",
  },
  locate: {
    title: "Modelle aus dem alten Liftoff holen",
    text: "Das alte Liftoff läuft nur unter Windows. Kopiere dort diese zwei Ordner zusammen in einen neuen, zum Beispiel auf einen USB-Stick oder in deine Cloud:",
    models: "Deine Modelle",
    airfoils: "Deine Profile",
    tip: "Gib eine Zeile unter Windows in die Adresszeile des Explorers ein, dann öffnet sich der Ordner. Hast du nie eigene Profile angelegt, reicht der erste.",
    choose: "Ordner wählen…",
    nothing: "In diesem Ordner sind keine Modelle und keine eigenen Profile aus dem alten Liftoff.",
  },
  found: {
    title: "Willkommen zurück",
    titleLater: "Alte Modelle übernehmen",
    text: (count: number) =>
      count === 0
        ? "Hier liegen eigene Profile aus dem alten Liftoff."
        : `Hier ${count === 1 ? "liegt 1 Modell" : `liegen ${count} Modelle`} aus dem alten Liftoff. Was möchtest du übernehmen?`,
    variants: (count: number) => (count === 1 ? "1 Variante" : `${count} Varianten`),
    missing: (names: string) => `Profil fehlt: ${names}. Du kannst es später ersetzen.`,
    present: "Schon im neuen Ordner. Eine weitere Kopie bekommt eine Nummer.",
    unreadable: (names: string) => `Nicht lesbar: ${names}`,
    folder: "Die Modelle kommen nach",
    change: "Ändern…",
    airfoils: (names: string) => `Eigene Profile mitnehmen: ${names}`,
    airfoilsHint: "Neue und geänderte. Ein geändertes Profil kommt als eigene Kopie, das mitgelieferte bleibt daneben.",
    safe: "Wir kopieren nur. Das alte Liftoff und seine Dateien bleiben unverändert.",
    take: (count: number) => (count === 0 ? "Profile übernehmen" : count === 1 ? "1 Modell übernehmen" : `${count} Modelle übernehmen`),
    copying: "Wird kopiert…",
    skip: "Nichts übernehmen",
    cancel: "Abbrechen",
  },
  compare: {
    title: "So rechnet das neue Liftoff",
    text: "Einige Fehler der alten Version sind behoben. Darum können sich Zahlen leicht ändern. Das sind deine Modelle im Vergleich:",
    model: "Modell",
    centerOfGravity: "Schwerpunkt, Stufe «Sicher»",
    glide: "Beste Gleitzahl",
    before: "bisher",
    now: "neu",
    notable: (names: string) => `Der Schwerpunkt verschiebt sich spürbar bei: ${names}. Prüfe den Wert, bevor du am Modell etwas änderst.`,
    modern: "Neu rechnen",
    modernHint: "Empfohlen. Mit den behobenen Fehlern.",
    classic: "Wie bisher rechnen",
    classicHint: "Gleiche Zahlen wie im alten Liftoff, samt seinen Fehlern.",
    later: "Du kannst das jederzeit in den Einstellungen ändern.",
  },
  places: {
    title: "Wo du alles wiederfindest",
    text: "Einen Knopf zum Rechnen gibt es nicht mehr. Jede Änderung rechnet sofort alles neu.",
    before: "Im alten Liftoff",
    now: "Hier",
    rows: [
      ["Basisdaten", "Auslegung"],
      ["Flügelgeometrie", "Form"],
      ["Berechnungen", "Schwerpunkt, Leistung, Holm, Steckung"],
      ["Profileverwaltung", "Profile"],
      ["Modellauslegung drucken", "Berichte"],
    ],
    howToStop: "Das alte Liftoff zeigt den Hinweis bei jedem Start. So schaltest du ihn ab: Menü «?», dann «Automatisch auf neue Programmversionen prüfen» anklicken.",
    done: "Zu den Modellen",
    copied: (models: number, airfoils: number) =>
      `${[models === 0 ? "" : models === 1 ? "1 Modell" : `${models} Modelle`, airfoils === 0 ? "" : airfoils === 1 ? "1 eigenes Profil" : `${airfoils} eigene Profile`]
        .filter(Boolean)
        .join(" und ")} ins neue Liftoff kopiert`,
    nothingCopied: "Das alte Liftoff ist noch da",
    oldApp: "Das alte Liftoff kannst du weiter benutzen oder in den Windows-Einstellungen deinstallieren. Änderungen dort erscheinen hier nicht.",
    originals: "Deine alten Dateien sind unverändert. Änderungen dort erscheinen hier nicht.",
  },
  tour: {
    count: (n: number, count: number) => `${n} von ${count}`,
    skip: "Beenden",
    done: "Fertig",
    steps: [
      { title: "Ändere die Spannweite", text: "Tippe zum Beispiel 3000 ein und drücke Enter. Das Modell wächst mit." },
      { title: "Hier stehen die Ergebnisse", text: "Der Schwerpunkt zählt ab der Vorderkante an der Wurzel. Alle Werte rechnen bei jeder Änderung mit." },
      { title: "So geht es weiter", text: "Jede Karte führt zum nächsten Schritt, von der Form bis zum Plan für die Werkstatt." },
      { title: "Wenn du etwas nicht kennst", text: "«i» neben einer Zahl erklärt sie kurz. «?» öffnet die Hilfe. Im Menü «Hilfe» startest du diesen Rundgang wieder." },
    ],
  },
};

type Texts = typeof de;

const en: Texts = {
  step: (n, count) => `Step ${n} of ${count}`,
  searching: "Liftoff is looking for models of the old version…",
  ownVersion: "own version",
  next: "Continue",
  back: "Back",
  newcomer: {
    title: "Welcome to Liftoff",
    text: "Design a model glider and see at once where its center of gravity is and how well it glides.",
    create: "Create your first model",
    createHint: "Start with wingspan and weight. Liftoff suggests the rest.",
    sample: "Look at a sample",
    sampleHint: "The Quasar E is complete. You cannot break anything.",
    skip: "Start without the tour",
    old: "I have models from the old Liftoff",
  },
  locate: {
    title: "Get models from the old Liftoff",
    text: "The old Liftoff only runs on Windows. Copy these two folders there into a new one, for example on a USB stick or in your cloud:",
    models: "Your models",
    airfoils: "Your airfoils",
    tip: "On Windows, type a line into the address bar of the Explorer to open the folder. If you never made airfoils of your own, the first one is enough.",
    choose: "Choose folder…",
    nothing: "This folder has no models and no airfoils of your own from the old Liftoff.",
  },
  found: {
    title: "Welcome back",
    titleLater: "Bring over old models",
    text: (count) =>
      count === 0
        ? "There are airfoils of your own from the old Liftoff."
        : `There ${count === 1 ? "is 1 model" : `are ${count} models`} from the old Liftoff. What do you want to bring over?`,
    variants: (count) => (count === 1 ? "1 variant" : `${count} variants`),
    missing: (names) => `Missing airfoil: ${names}. You can replace it later.`,
    present: "Already in the new folder. Another copy gets a number.",
    unreadable: (names) => `Not readable: ${names}`,
    folder: "The models go to",
    change: "Change…",
    airfoils: (names) => `Bring over your own airfoils: ${names}`,
    airfoilsHint: "New and changed ones. A changed airfoil comes as your own copy next to the included one.",
    safe: "We only copy. The old Liftoff and its files stay as they are.",
    take: (count) => (count === 0 ? "Bring over airfoils" : count === 1 ? "Bring over 1 model" : `Bring over ${count} models`),
    copying: "Copying…",
    skip: "Bring over nothing",
    cancel: "Cancel",
  },
  compare: {
    title: "How the new Liftoff calculates",
    text: "Some errors of the old version are fixed, so numbers can change a little. These are your models compared:",
    model: "Model",
    centerOfGravity: "Center of gravity, level “Safe”",
    glide: "Best glide ratio",
    before: "before",
    now: "new",
    notable: (names) => `The center of gravity moves noticeably for: ${names}. Check the value before you change anything on your model.`,
    modern: "Calculate the new way",
    modernHint: "Recommended. With the errors fixed.",
    classic: "Calculate as before",
    classicHint: "Same numbers as in the old Liftoff, including its errors.",
    later: "You can change this in the settings at any time.",
  },
  places: {
    title: "Where to find everything",
    text: "There is no button to calculate anymore. Every change calculates everything at once.",
    before: "In the old Liftoff",
    now: "Here",
    rows: [
      ["Basic data", "Design"],
      ["Wing geometry", "Shape"],
      ["Calculations", "Center of gravity, performance, spar, joiner"],
      ["Airfoil management", "Airfoils"],
      ["Print model design", "Reports"],
    ],
    howToStop: "The old Liftoff shows the hint at every start. To turn it off, open the menu “?” and click “Automatically check for updates”.",
    done: "Go to the models",
    copied: (models, airfoils) =>
      `Copied ${[models === 0 ? "" : models === 1 ? "1 model" : `${models} models`, airfoils === 0 ? "" : airfoils === 1 ? "1 airfoil of your own" : `${airfoils} airfoils of your own`]
        .filter(Boolean)
        .join(" and ")} to the new Liftoff`,
    nothingCopied: "The old Liftoff is still there",
    oldApp: "You can keep using the old Liftoff or uninstall it in the Windows settings. Changes there do not show up here.",
    originals: "Your old files are unchanged. Changes there do not show up here.",
  },
  tour: {
    count: (n, count) => `${n} of ${count}`,
    skip: "End tour",
    done: "Done",
    steps: [
      { title: "Change the wingspan", text: "For example, type 3000 and press Enter. The model grows with it." },
      { title: "The results are here", text: "The center of gravity is measured from the leading edge at the wing root. All values follow every change." },
      { title: "Where to go next", text: "Each card leads to the next step, from the shape to the plan for your workshop." },
      { title: "If something is new to you", text: "“i” next to a number explains it. “?” opens the help. You can start this tour again in the menu “Help”." },
    ],
  },
};

export const welcomeTexts: Record<Language, Texts> = { de, en };
