// Builds the pages that the apps share with the desktop app. Xcode runs this in every build, and
// `src/android/build-assets.mjs` uses it.
// Node removes the types, so no package is needed. `tsc -p src/ios/Web` checks them.
import { copyFileSync, mkdirSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { basename, dirname, join, resolve } from "node:path";
import { LANGUAGES, helpPages } from "./help.mjs";

const root = import.meta.dirname;

/** `replaced` has files that stand in for the ones of the same name in `Web`. `changes` are the folders for the help. */
export function buildPages(output, { replaced = {}, changes = [join(root, "Help")], html = (text) => text } = {}) {
  rmSync(output, { recursive: true, force: true });
  mkdirSync(output, { recursive: true });
  const built = new Set();
  const pages = join(root, "Web");

  /** With everything that the file imports. All files end up in one folder. */
  function build(file) {
    file = (dirname(file) === pages && replaced[basename(file)]) || file;
    if (built.has(file)) return;
    if ([...built].some((other) => basename(other) === basename(file))) throw new Error(`Two files have the name ${basename(file)}`);
    built.add(file);
    const code = stripTypeScriptTypes(readFileSync(file, "utf8")).replace(/((?:from|import)\s+")(\.[^"]+)\.ts"/g, (_, start, path) => {
      build(resolve(dirname(file), `${path}.ts`));
      return `${start}./${basename(path)}.js"`;
    });
    writeFileSync(join(output, basename(file).replace(/\.ts$/, ".js")), code);
  }

  for (const name of readdirSync(pages)) {
    if (name.endsWith(".ts")) build(join(pages, name));
    else if (name.endsWith(".html")) writeFileSync(join(output, name), html(readFileSync(join(pages, name), "utf8")));
    else if (name.endsWith(".css")) copyFileSync(join(pages, name), join(output, name));
  }
  for (const name of ["styles.css", "windows.css", "welcome.css", "testflight.css", "crashes.css"]) copyFileSync(join(root, "../desktop/ui", name), join(output, name));
  copyFileSync(join(root, "../../assets/app-icon/liftoff.svg"), join(output, "icon.svg"));
  for (const language of LANGUAGES) {
    mkdirSync(join(output, "help", language), { recursive: true });
    for (const [name, text] of helpPages(language, changes)) writeFileSync(join(output, "help", language, name), text);
  }
}

if (realpathSync(process.argv[1]) === import.meta.filename) buildPages(resolve(process.argv[2]));
