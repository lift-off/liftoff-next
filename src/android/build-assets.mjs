// Builds the assets of the app: the pages that all apps share, the texts and the airfoils. Gradle runs this.
import { copyFileSync, cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { buildPages } from "../ios/build-pages.mjs";

const root = import.meta.dirname;
const output = resolve(process.argv[2]);
rmSync(output, { recursive: true, force: true });
mkdirSync(output, { recursive: true });

const pages = join(output, "Pages");
buildPages(pages, {
  replaced: { "touchtexts.ts": join(root, "Web/touchtexts.ts") },
  changes: [join(root, "../ios/Help"), join(root, "Help")],
  // Before all modules.
  html: (text) => text.replace("<head>", '<head>\n    <script src="bridge.js"></script>'),
});
copyFileSync(join(root, "Web/bridge.js"), join(pages, "bridge.js"));

cpSync(join(root, "../../data/airfoils"), join(output, "airfoils"), { recursive: true });
copyFileSync(join(root, "THIRD-PARTY.txt"), join(output, "THIRD-PARTY.txt"));
copyFileSync(join(root, "../shared/airfoil-analysis/LICENSE-NeuralFoil.txt"), join(output, "LICENSE-NeuralFoil.txt"));

/** The texts of the iOS app, and in `texts.json` the ones that only Android has. By key, first English, then German. */
const texts = {};
const { strings } = JSON.parse(readFileSync(join(root, "../ios/Liftoff/Localizable.xcstrings"), "utf8"));
for (const [key, { localizations = {} }] of Object.entries(strings)) {
  const text = (language) => localizations[language]?.stringUnit.value ?? key;
  texts[key] = [text("en"), text("de")];
}
for (const [key, german] of Object.entries(JSON.parse(readFileSync(join(root, "texts.json"), "utf8")))) {
  if (texts[key]) throw new Error(`The iOS app has the text "${key}", too`);
  texts[key] = [key, german];
}
writeFileSync(join(output, "texts.json"), JSON.stringify(texts));
