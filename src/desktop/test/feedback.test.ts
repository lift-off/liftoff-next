import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { ISSUE_FORMS, issueLink } from "../ui/feedback.ts";

test("every issue form exists and has the field that the app fills in", () => {
  for (const form of ISSUE_FORMS) {
    const file = new URL(`../../../.github/ISSUE_TEMPLATE/${form}`, import.meta.url);
    assert.ok(existsSync(file), form);
    assert.match(readFileSync(file, "utf8"), /^ {4}id: version$/m);
  }
  assert.equal(
    issueLink("1-bug.yml", { version: "0.9.0", system: "windows" }),
    "https://github.com/lift-off/liftoff-next/issues/new?template=1-bug.yml&version=Liftoff%200.9.0%2C%20windows",
  );
});
