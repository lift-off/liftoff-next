// Builds the pages that the app shares with the desktop app. Xcode runs this in every build.
// Node removes the types, so no package is needed. `tsc -p apps/ios/Web` checks them.
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { basename, dirname, join, resolve } from "node:path";
import { LANGUAGES, helpPages } from "./help.mjs";

const root = import.meta.dirname;
const output = resolve(process.argv[2]);
rmSync(output, { recursive: true, force: true });
mkdirSync(output, { recursive: true });

const built = new Set();

/** With everything that the file imports. All files end up in one folder. */
function build(file) {
  if (built.has(file)) return;
  if ([...built].some((other) => basename(other) === basename(file))) throw new Error(`Two files have the name ${basename(file)}`);
  built.add(file);
  const code = stripTypeScriptTypes(readFileSync(file, "utf8")).replace(/((?:from|import)\s+")(\.[^"]+)\.ts"/g, (_, start, path) => {
    build(resolve(dirname(file), `${path}.ts`));
    return `${start}./${basename(path)}.js"`;
  });
  writeFileSync(join(output, basename(file).replace(/\.ts$/, ".js")), code);
}

const pages = join(root, "Web");
for (const name of readdirSync(pages)) {
  if (name.endsWith(".ts")) build(join(pages, name));
  else if (/\.(html|css)$/.test(name)) copyFileSync(join(pages, name), join(output, name));
}
for (const name of ["styles.css", "windows.css", "welcome.css", "testflight.css", "crashes.css"]) copyFileSync(join(root, "../desktop/ui", name), join(output, name));
copyFileSync(join(root, "../../assets/app-icon/liftoff.svg"), join(output, "icon.svg"));
for (const language of LANGUAGES) {
  mkdirSync(join(output, "help", language), { recursive: true });
  for (const [name, text] of helpPages(language)) writeFileSync(join(output, "help", language, name), text);
}
