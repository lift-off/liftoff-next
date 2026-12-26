export type Language = "de" | "en";

const de = {
  models: "Beispiele",
  notSaved: "Testversion. Änderungen gehen beim Beenden verloren.",
  views: "Ansicht",
  viewNames: ["Form", "Schwerpunkt", "Leistung", "Holm", "Steckung"],
  later: "Folgt später",
  undo: "Widerrufen",
  redo: "Wiederholen",
  drawing: "Zeichnung der rechten Flügelhälfte mit Höhenleitwerk. Pfeiltasten verschieben den gewählten Schnitt.",
  hint: "Punkte und Flächen ziehen. Doppelklick auf den Flügel fügt einen Knick ein. Umschalt hält die Richtung.",
  grid: (mm: number) => `Raster ${mm} mm`,
  centerOfGravityShort: "SP",
  neutralPointShort: "NP",
  provisional: "vorläufig",
  inputs: "Eingaben",
  section: "Schnitt",
  root: "Wurzel",
  panelBreak: (n: number) => `Knick ${n}`,
  tip: "Randbogen",
  surfaces: { wing: "Tragflügel", horizontalTail: "Höhenleitwerk" },
  insertBreak: "Knick einfügen",
  deleteBreak: "Löschen",
  designGroup: "Auslegung",
  range: (min: string, max: string) => `Erlaubt: ${min} bis ${max}`,
  explain: (term: string) => `Was bedeutet ${term}?`,
  terms: {
    positionMm: ["Abstand", "Von der Mitte des Rumpfs bis zu diesem Schnitt."],
    chordMm: ["Tiefe", "Von der Nase bis zur Endkante."],
    sweepOffsetMm: [
      "Pfeilung",
      "So weit liegt die Nase dieses Schnitts hinter der Nase der Wurzel. Nach vorn ist der Wert negativ. Es ist ein Abstand, kein Winkel.",
    ],
    thicknessPercent: ["Profildicke", "Grösste Dicke des Profils in Prozent der Tiefe. Wirkt in dieser Testversion noch nicht."],
    sparWidthMm: ["Holmbreite", "Breite des Holms an diesem Schnitt. Wirkt in dieser Testversion noch nicht."],
    distanceFromWingMm: ["Abstand", "Von der Nase der Flügelwurzel bis zur Nase der Leitwerkswurzel."],
    wingLoadingGPerDm2: ["Flächenbelastung", "Gewicht pro Quadratdezimeter Flügel. Daraus ergibt sich das Fluggewicht."],
    staticMarginPercent: [
      "Stabilitätsmass",
      "So weit liegt der Schwerpunkt vor dem Neutralpunkt, in Prozent der Bezugsflügeltiefe. Mehr heisst stabiler.",
    ],
    centerOfGravityMm: [
      "Schwerpunkt",
      "Hier soll das Modell waagrecht balancieren, gemessen ab der Nase der Wurzel. Der Wert ist noch eine grobe Schätzung. Bitte nicht danach bauen oder fliegen.",
    ],
    neutralPointMm: [
      "Neutralpunkt",
      "Liegt der Schwerpunkt dahinter, ist das Modell nicht mehr stabil. Der Wert ist noch eine grobe Schätzung ohne Rumpf und Profil.",
    ],
    massG: ["Fluggewicht", "Flügelfläche mal Flächenbelastung."],
    areaDm2: ["Flügelfläche", "Grundriss beider Flügelhälften."],
    aspectRatio: ["Streckung", "Spannweite im Quadrat durch Flügelfläche. Schlanke Flügel haben eine hohe Streckung."],
    meanAerodynamicChordMm: [
      "Bezugsflügeltiefe",
      "Aerodynamisches Mittel der Flügeltiefe. Auf sie bezieht sich das Stabilitätsmass.",
    ],
  },
  menu: {
    about: "Über Liftoff",
    hide: "Liftoff ausblenden",
    hideOthers: "Andere ausblenden",
    showAll: "Alle einblenden",
    quit: "Liftoff beenden",
    edit: "Bearbeiten",
    undo: "Widerrufen",
    redo: "Wiederholen",
    cut: "Ausschneiden",
    copy: "Kopieren",
    paste: "Einsetzen",
    selectAll: "Alles auswählen",
    view: "Darstellung",
    theme: "Papier oder Blaupause",
    language: "English",
    model: "Modell",
    insertBreak: "Knick einfügen",
    deleteBreak: "Knick löschen",
    window: "Fenster",
    minimize: "Im Dock ablegen",
    fullscreen: "Vollbild",
  },
};

export type Texts = typeof de;
export type Term = keyof Texts["terms"];

const en: Texts = {
  models: "Samples",
  notSaved: "Test version. Changes are lost when you quit.",
  views: "View",
  viewNames: ["Shape", "Center of gravity", "Performance", "Spar", "Joiner"],
  later: "Coming later",
  undo: "Undo",
  redo: "Redo",
  drawing: "Drawing of the right wing half with horizontal tail. Arrow keys move the selected section.",
  hint: "Drag points and panels. Double-click the wing to insert a panel break. Shift keeps the direction.",
  grid: (mm) => `Grid ${mm} mm`,
  centerOfGravityShort: "CG",
  neutralPointShort: "NP",
  provisional: "provisional",
  inputs: "Inputs",
  section: "Section",
  root: "Root",
  panelBreak: (n) => `Panel break ${n}`,
  tip: "Tip",
  surfaces: { wing: "Wing", horizontalTail: "Horizontal tail" },
  insertBreak: "Insert break",
  deleteBreak: "Delete",
  designGroup: "Design",
  range: (min, max) => `Allowed: ${min} to ${max}`,
  explain: (term) => `What does ${term} mean?`,
  terms: {
    positionMm: ["Position", "From the center of the fuselage to this section."],
    chordMm: ["Chord", "From the leading edge to the trailing edge."],
    sweepOffsetMm: [
      "Sweep offset",
      "How far the leading edge of this section lies behind the leading edge of the root. Negative means forward. It is a distance, not an angle.",
    ],
    thicknessPercent: ["Thickness", "Largest thickness of the airfoil in percent of the chord. Has no effect yet in this test version."],
    sparWidthMm: ["Spar width", "Width of the spar at this section. Has no effect yet in this test version."],
    distanceFromWingMm: ["Distance", "From the leading edge of the wing root to the leading edge of the tail root."],
    wingLoadingGPerDm2: ["Wing loading", "Weight per square decimeter of wing. It gives the flying weight."],
    staticMarginPercent: [
      "Static margin",
      "How far the center of gravity lies in front of the neutral point, in percent of the mean aerodynamic chord. More means more stable.",
    ],
    centerOfGravityMm: [
      "Center of gravity",
      "The model should balance here, measured from the leading edge of the root. The value is still a rough estimate. Do not build or fly by it.",
    ],
    neutralPointMm: [
      "Neutral point",
      "With the center of gravity behind it, the model is no longer stable. The value is still a rough estimate without fuselage and airfoil.",
    ],
    massG: ["Flying weight", "Wing area times wing loading."],
    areaDm2: ["Wing area", "Plan view of both wing halves."],
    aspectRatio: ["Aspect ratio", "Wingspan squared divided by wing area. Slender wings have a high aspect ratio."],
    meanAerodynamicChordMm: ["MAC", "Mean aerodynamic chord: the aerodynamic mean of the chord. The static margin refers to it."],
  },
  menu: {
    about: "About Liftoff",
    hide: "Hide Liftoff",
    hideOthers: "Hide Others",
    showAll: "Show All",
    quit: "Quit Liftoff",
    edit: "Edit",
    undo: "Undo",
    redo: "Redo",
    cut: "Cut",
    copy: "Copy",
    paste: "Paste",
    selectAll: "Select All",
    view: "View",
    theme: "Paper or Blueprint",
    language: "Deutsch",
    model: "Model",
    insertBreak: "Insert Panel Break",
    deleteBreak: "Delete Panel Break",
    window: "Window",
    minimize: "Minimize",
    fullscreen: "Full Screen",
  },
};

export const texts: Record<Language, Texts> = { de, en };

export function sectionName(t: Texts, count: number, index: number): string {
  if (index === 0) return t.root;
  return index === count - 1 ? t.tip : t.panelBreak(index);
}

/** Reads a number with a decimal point or comma. */
export function parseNumber(text: string): number | undefined {
  const plain = text.trim().replace(/['’\s]/g, "").replace("−", "-").replace(",", ".");
  return /^[-+]?(\d+\.?\d*|\.\d+)$/.test(plain) ? Number(plain) : undefined;
}
