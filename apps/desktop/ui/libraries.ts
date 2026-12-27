export interface Library {
  name: string;
  version: string;
  license: string;
  url: string;
  /** License texts and notices. */
  texts: string[];
}

const RULE = /^={78}$/m;
const LIBRARY = /^(\S+) (\S+) \((.+)\), (https?:\/\/\S+)$/;
const NOTICE = /^Notice of (\S+) (\S+):$/;

/** Reads THIRD-PARTY.txt, where each section has some libraries and then the text for all of them. */
export function parseLibraries(content: string): Library[] {
  const libraries = new Map<string, Library>();
  const notices: { key: string; text: string }[] = [];
  for (const section of content.split(RULE)) {
    const lines = section.trim().split("\n");
    const notice = NOTICE.exec(lines[0]!);
    if (notice) {
      notices.push({ key: `${notice[1]} ${notice[2]}`, text: lines.slice(1).join("\n").trim() });
      continue;
    }
    const isLibrary = (line: string) => LIBRARY.test(line);
    const text = lines.slice(lines.findLastIndex(isLibrary) + 1).join("\n").trim();
    for (const line of lines.filter(isLibrary)) {
      const [, name, version, license, url] = LIBRARY.exec(line) as unknown as [string, string, string, string, string];
      const key = `${name} ${version}`;
      const library = libraries.get(key) ?? { name, version, license: license.replaceAll("  ", " "), url, texts: [] };
      library.texts.push(text);
      libraries.set(key, library);
    }
  }
  for (const { key, text } of notices) libraries.get(key)?.texts.push(text);
  return [...libraries.values()].sort((a, b) => a.name.localeCompare(b.name));
}
