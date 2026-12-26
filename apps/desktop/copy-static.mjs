import { copyFileSync, cpSync } from "node:fs";

for (const file of ["index.html", "styles.css"]) {
  copyFileSync(new URL(`ui/${file}`, import.meta.url), new URL(`dist/${file}`, import.meta.url));
}
for (const language of ["de", "en"]) {
  cpSync(new URL(`../../help/${language}`, import.meta.url), new URL(`dist/help/${language}`, import.meta.url), { recursive: true });
}
