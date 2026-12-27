import type { About } from "./backend.ts";

const NEW_ISSUE = "https://github.com/lift-off/liftoff-next/issues/new";
const ADDRESS = "liftoff@idev.ch";

/** The files in .github/ISSUE_TEMPLATE, in the order of `Texts.feedback.kinds`. */
export const ISSUE_FORMS = ["1-bug.yml", "2-wrong-result.yml", "3-wish-or-question.yml"];

type Build = Pick<About, "version" | "system">;

const buildText = ({ version, system }: Build) => `Liftoff ${version}, ${system}`;

export function issueLink(form: string, build: Build): string {
  return `${NEW_ISSUE}?template=${form}&version=${encodeURIComponent(buildText(build))}`;
}

export function mailLink(subject: string, question: string, build: Build): string {
  const body = `${question}\r\n\r\n\r\n\r\n--\r\n${buildText(build)}`;
  return `mailto:${ADDRESS}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`;
}
