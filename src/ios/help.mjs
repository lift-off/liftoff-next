// The help of the desktop app with the parts in `Help` that differ on iPhone and iPad.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const root = import.meta.dirname;

export const LANGUAGES = ["de", "en"];

const ONLY_ON_DESKTOP = ["command-line.md"];

/**
 * File names and texts. A part replaces the one with the same heading. Without a text, it removes it.
 * The parts of a later folder in `changes` win.
 */
export function helpPages(language, changes = [join(root, "Help")]) {
  const shared = join(root, "../../help", language);
  const pages = new Map(readdirSync(shared).filter((name) => !ONLY_ON_DESKTOP.includes(name)).map((name) => [name, readFileSync(join(shared, name), "utf8")]));
  for (const folder of changes) {
    const own = join(folder, language);
    for (const name of readdirSync(own)) {
      if (!pages.has(name)) throw new Error(`The help has no page ${name}`);
      pages.set(name, withParts(pages.get(name), readFileSync(join(own, name), "utf8"), `${language}/${name}`));
    }
  }
  return [...pages];
}

function withParts(text, changes, name) {
  const parts = partsOf(text);
  for (const [heading, { body }] of partsOf(changes)) {
    const part = parts.get(heading);
    if (!part) throw new Error(`${name} has no heading "${heading}"`);
    if (body === "") parts.delete(heading);
    else part.body = body;
  }
  return [...parts].map(([heading, { anchor, body }]) => `${anchor}${heading}\n\n${body}\n`).join("\n");
}

/** By heading. An anchor belongs to the heading below it. */
function partsOf(text) {
  const parts = new Map();
  for (const [, anchor = "", heading, body] of text.matchAll(/^(<a id="[^"]*"><\/a>\n)?(#{1,2} .+)\n([^]*?)(?=^(?:<a id="[^"]*"><\/a>\n)?#{1,2} |(?![^]))/gm)) {
    parts.set(heading, { anchor, body: body.trim() });
  }
  return parts;
}
