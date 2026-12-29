import { element } from "./dom.ts";

export type Block =
  | { kind: "heading"; level: number; text: string; anchor: string | undefined }
  | { kind: "paragraph" | "tip"; text: string }
  | { kind: "list"; isOrdered: boolean; items: string[] }
  | { kind: "table"; rows: string[][] };

const ANCHOR = /^<a id="([\w-]+)"><\/a>$/;

/** Reads the part of Markdown that the help pages use. An anchor belongs to the heading below it. */
export function parseMarkdown(markdown: string): Block[] {
  let anchor: string | undefined;
  return markdown.replaceAll("\r", "").split(/\n(?:\s*\n)+|\n(?=#)/).flatMap((part): Block[] => {
    const lines = part.trim().split("\n");
    const first = lines[0]!;
    if (first === "") return [];
    const found = ANCHOR.exec(first)?.[1];
    if (found !== undefined) {
      anchor = found;
      return [];
    }
    const heading = /^(#+) (.*)/.exec(first);
    if (heading) {
      const block: Block = { kind: "heading", level: heading[1]!.length, text: heading[2]!, anchor };
      anchor = undefined;
      return [block];
    }
    if (first.startsWith("|")) {
      const rows = lines.map((line) => line.trim().slice(1, -1).split("|").map((cell) => cell.trim()));
      return [{ kind: "table", rows: rows.filter((cells) => !cells.every((cell) => /^:?-+:?$/.test(cell))) }];
    }
    const item = /^(?:-|\d+\.) /;
    if (item.test(first)) return [{ kind: "list", isOrdered: !first.startsWith("-"), items: lines.map((line) => line.replace(item, "")) }];
    if (first.startsWith("> ")) return [{ kind: "tip", text: lines.map((line) => line.replace(/^> ?/, "")).join(" ") }];
    return [{ kind: "paragraph", text: lines.join(" ") }];
  });
}

/** The text without the marks for bold, code and links. */
export function plainText(text: string): string {
  return text.replace(/\*\*|`/g, "").replace(/\[([^\]]+)\]\([^)]+\)/g, "$1");
}

/** `follow` gets the target of a clicked link. */
export function markdownElements(blocks: Block[], follow: (target: string) => void): HTMLElement[] {
  const inline = (text: string) => inlineNodes(text, follow);
  return blocks.map((block) => {
    switch (block.kind) {
      case "heading": {
        const heading = element(`h${Math.min(block.level, 4)}` as "h2", {}, ...inline(block.text));
        if (block.anchor !== undefined) heading.dataset["anchor"] = block.anchor;
        return heading;
      }
      case "paragraph":
        return element("p", {}, ...inline(block.text));
      case "tip":
        return element("p", { className: "tip" }, ...inline(block.text));
      case "list":
        return element(block.isOrdered ? "ol" : "ul", {}, ...block.items.map((item) => element("li", {}, ...inline(item))));
      case "table": {
        const [head = [], ...rows] = block.rows;
        return element(
          "table",
          {},
          element("thead", {}, element("tr", {}, ...head.map((cell) => element("th", { scope: "col" }, ...inline(cell))))),
          element("tbody", {}, ...rows.map((cells) => element("tr", {}, ...cells.map((cell) => element("td", {}, ...inline(cell)))))),
        );
      }
    }
  });
}

function inlineNodes(text: string, follow: (target: string) => void): (Node | string)[] {
  return text.split(/(`[^`]+`|\*\*[^*]+\*\*|\[[^\]]+\]\([^)]+\))/).map((part) => {
    if (part.startsWith("`")) return element("code", { textContent: part.slice(1, -1) });
    if (part.startsWith("**")) return element("b", { textContent: part.slice(2, -2) });
    const link = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(part);
    if (!link) return part;
    const button = element("button", { type: "button", className: "link", textContent: link[1]! });
    button.addEventListener("click", () => follow(link[2]!));
    return button;
  });
}
