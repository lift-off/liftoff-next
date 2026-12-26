import { copyFileSync } from "node:fs";

for (const file of ["index.html", "styles.css"]) {
  copyFileSync(new URL(`ui/${file}`, import.meta.url), new URL(`dist/${file}`, import.meta.url));
}
