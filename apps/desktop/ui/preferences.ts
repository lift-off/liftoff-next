import type { Settings } from "./backend.ts";
import type { Language } from "./texts.ts";

const prefersDark = window.matchMedia("(prefers-color-scheme: dark)");

export function languageOf({ language }: Settings): Language {
  return language ?? (navigator.language.startsWith("de") ? "de" : "en");
}

export function themeOf({ theme }: Settings): "paper" | "blueprint" {
  return theme ?? (prefersDark.matches ? "blueprint" : "paper");
}

/** Dresses the window. Also follows the system if the user wants that. */
export function showTheme(settings: () => Settings): void {
  const show = () => (document.documentElement.dataset["theme"] = themeOf(settings()));
  show();
  prefersDark.onchange = show;
}

export function isWindows(): boolean {
  return navigator.platform.startsWith("Win");
}

export function markSystem(): void {
  if (navigator.platform.startsWith("Mac")) document.documentElement.dataset["os"] = "mac";
}
