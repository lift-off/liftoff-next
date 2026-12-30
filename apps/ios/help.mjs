// The help of the desktop app with the parts in `Help` that differ on iPhone and iPad.
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const root = import.meta.dirname;

export const LANGUAGES = ["de", "en"];

const ONLY_ON_DESKTOP = ["command-line.md"];

/** File names and texts. A part replaces the one with the same heading. Without a text, it removes it. */
export function helpPages(language) {
  const shared = join(root, "../../help", language);
  const own = join(root, "Help", language);
  for (const name of readdirSync(own)) {
    if (!existsSync(join(shared, name))) throw new Error(`The help has no page ${name}`);
  }
  const names = readdirSync(shared).filter((name) => !ONLY_ON_DESKTOP.includes(name));
  return names.map((name) => {
    const text = readFileSync(join(shared, name), "utf8");
    const file = join(own, name);
    return [name, existsSync(file) ? withParts(text, readFileSync(file, "utf8"), `${language}/${name}`) : text];
  });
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
