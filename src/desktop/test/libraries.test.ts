import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parseLibraries } from "../ui/libraries.ts";

const content = readFileSync(new URL("../src-tauri/THIRD-PARTY.txt", import.meta.url), "utf8");

test("every library in the list has its license text", () => {
  const libraries = parseLibraries(content);
  const names = new Set([...content.matchAll(/^(\S+ \S+) \(.+\), http/gm)].map(([, name]) => name));
  assert.ok(names.size > 200);
  assert.equal(libraries.length, names.size);
  for (const { name, texts } of libraries) {
    assert.ok(texts.length > 0 && texts.every((text) => text.length > 100), name);
  }
});

test("a library with several licenses has all texts", () => {
  const dpi = parseLibraries(content).find(({ name }) => name === "dpi");
  assert.equal(dpi?.license, "Apache-2.0 AND MIT");
  assert.equal(dpi?.texts.length, 2);
});
