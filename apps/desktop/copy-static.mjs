import { copyFileSync, cpSync } from "node:fs";

for (const file of ["index.html", "about.html", "settings.html", "help.html", "styles.css", "windows.css", "testflight.css", "crashes.css", "sparbuild.css", "updates.css", "welcome.css"]) {
  copyFileSync(new URL(`ui/${file}`, import.meta.url), new URL(`dist/${file}`, import.meta.url));
}
copyFileSync(new URL("../../assets/app-icon/liftoff.svg", import.meta.url), new URL("dist/icon.svg", import.meta.url));
for (const language of ["de", "en"]) {
  cpSync(new URL(`../../help/${language}`, import.meta.url), new URL(`dist/help/${language}`, import.meta.url), { recursive: true });
}
