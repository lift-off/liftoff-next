import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";
import { HELP_PAGES, TERM_HELP, VIEW_HELP, findSections, parseTarget } from "../ui/help.ts";
import type { HelpPageName, HelpTarget } from "../ui/help.ts";
import { parseMarkdown, plainText } from "../ui/markdown.ts";
import type { Block } from "../ui/markdown.ts";
import { LANGUAGES, helpPages } from "../../ios/help.mjs";

const folder = (language: string) => new URL(`../../../help/${language}/`, import.meta.url);
const read = (language: string, page: string) => readFileSync(new URL(`${page}.md`, folder(language)), "utf8");
const pagesOf = (language: string) => new Map(HELP_PAGES.map((page) => [page, parseMarkdown(read(language, page))] as const));
const anchorsOf = (blocks: Block[]) => blocks.flatMap((b) => (b.kind === "heading" && b.anchor !== undefined ? [b.anchor] : []));

function assertExists(pages: Map<HelpPageName, Block[]>, target: string, where: string): void {
  const { page, anchor } = parseTarget(target as HelpTarget);
  assert.ok(pages.has(page), `${where}: no page ${target}`);
  if (anchor !== undefined) assert.ok(anchorsOf(pages.get(page)!).includes(anchor), `${where}: no anchor ${target}`);
}

test("reads headings with anchors, lists, tables and tips", () => {
  const blocks = parseMarkdown('# A\n\nOne\ntwo.\n\n<a id="b"></a>\n## B\n\n- x\n- y\n\n1. z\n\n| p | q |\n|---|---|\n| 1 | 2 |\n\n> Tip\n');
  assert.deepEqual(blocks, [
    { kind: "heading", level: 1, text: "A", anchor: undefined },
    { kind: "paragraph", text: "One two." },
    { kind: "heading", level: 2, text: "B", anchor: "b" },
    { kind: "list", isOrdered: false, items: ["x", "y"] },
    { kind: "list", isOrdered: true, items: ["z"] },
    { kind: "table", rows: [["p", "q"], ["1", "2"]] },
    { kind: "tip", text: "Tip" },
  ]);
  assert.equal(plainText("**a**, `b` and [c](d.md#e)"), "a, b and c");
});

for (const language of ["de", "en"]) {
  test(`every link in the help exists (${language})`, () => {
    assert.deepEqual(readdirSync(folder(language)).sort(), HELP_PAGES.map((page) => `${page}.md`).sort());
    const pages = pagesOf(language);
    for (const target of [...Object.values(TERM_HELP), ...Object.values(VIEW_HELP), "airfoils#more"]) assertExists(pages, target, "app");
    for (const page of HELP_PAGES) {
      for (const [, link] of read(language, page).matchAll(/\]\(([^)]+)\)/g)) {
        assert.match(link!, /^[a-z-]+\.md(#[a-z-]+)?$/);
        assertExists(pages, link!.replace(".md", ""), page);
      }
    }
  });
}

/** The help in the app for iPhone and iPad. */
const mobilePages = (language: string) => new Map<string, string>(helpPages(language));

for (const language of LANGUAGES) {
  test(`every link in the help for iPhone and iPad exists (${language})`, () => {
    const texts = mobilePages(language);
    const pages = new Map([...texts].map(([name, text]) => [name.replace(".md", "") as HelpPageName, parseMarkdown(text)] as const));
    for (const target of [...Object.values(TERM_HELP), ...Object.values(VIEW_HELP), "airfoils#more"]) assertExists(pages, target, "app");
    for (const [name, text] of texts) {
      for (const [, link] of text.matchAll(/\]\(([^)]+)\)/g)) assertExists(pages, link!.replace(".md", ""), name);
      assert.doesNotMatch(text, /klick|\bclick|Papierkorb|\btrash|Menü «Ablage»|menu "File"/i, name);
    }
  });
}

test("both languages have the same structure", () => {
  const structure = (language: string) =>
    [...pagesOf(language)].map(([page, blocks]) => [page, blocks.map((b) => [b.kind, b.kind === "heading" ? b.anchor : b.kind === "list" ? b.items.length : b.kind === "table" ? b.rows.length : 0])]);
  assert.deepEqual(structure("de"), structure("en"));
});

test("the search finds sections and puts headings first", () => {
  const found = findSections(pagesOf("de"), ["neutralpunkt"]);
  assert.equal(found[0]!.title, "Schwerpunkt: Neutralpunkt");
  assert.ok(found.some(({ page }) => page === "shape"));
  assert.deepEqual(findSections(pagesOf("de"), ["gibtesnicht"]), []);
});
