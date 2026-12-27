import {
  automaticUpdate,
  downloadUpdate,
  findUpdate,
  installUpdate,
  loadAbout,
  onSettings,
  onUpdateProgress,
  openLink,
  skipUpdate,
} from "./backend.ts";
import type { AvailableUpdate, Settings, UpdateProblem } from "./backend.ts";
import { element } from "./dom.ts";
import { markdownElements, parseMarkdown } from "./markdown.ts";
import { languageOf } from "./preferences.ts";
import { texts } from "./texts.ts";
import type { Language, Texts } from "./texts.ts";

const RELEASES = "https://github.com/lift-off/liftoff-next/releases";
const HOUR_MS = 60 * 60 * 1000;

type State =
  | { kind: "hidden" | "checking" }
  | { kind: "upToDate"; version: string }
  | { kind: "available" | "downloading" | "downloaded" | "installing"; update: AvailableUpdate }
  | { kind: "failed"; problem: UpdateProblem };

/** Runs the action as soon as no model has unsaved changes. Does not run it if the user wants to go on working. */
type WhenSafe = (action: () => void | Promise<void>) => Promise<void>;

/** The card at the bottom left of the main window that tells about new versions and installs them. */
export class UpdateCard {
  readonly #card = element("section", { className: "update-card", role: "status", hidden: true });
  readonly #progress = element("progress", { max: 100 });
  readonly #whenSafe: WhenSafe;
  #language: Language;
  #state: State = { kind: "hidden" };

  constructor(settings: Settings, whenSafe: WhenSafe) {
    this.#language = languageOf(settings);
    this.#whenSafe = whenSafe;
    void onSettings((changed) => {
      if (languageOf(changed) === this.#language) return;
      this.#language = languageOf(changed);
      this.#render();
    });
    void onUpdateProgress((percent) => {
      if (percent !== null) this.#progress.value = percent;
    });
    void this.#checkQuietly();
    // The app decides how often it really asks. This only covers an app that runs for days.
    setInterval(() => void this.#checkQuietly(), HOUR_MS);
  }

  /** Puts the card at the end of `parent`. It takes its own space and covers nothing. */
  placeIn(parent: HTMLElement): void {
    if (this.#card.parentElement !== parent) parent.append(this.#card);
  }

  /** Always answers, also without an update. */
  async check(): Promise<void> {
    const { kind } = this.#state;
    if (kind === "checking" || kind === "downloading" || kind === "downloaded" || kind === "installing") return;
    this.#show({ kind: "checking" });
    try {
      const update = await findUpdate();
      this.#show(update ? { kind: "available", update } : { kind: "upToDate", version: (await loadAbout()).version });
    } catch (error) {
      this.#show({ kind: "failed", problem: error as UpdateProblem });
    }
    // In a low window, the card can lie below the visible part of the sidebar.
    this.#card.scrollIntoView({ block: "nearest" });
  }

  async #checkQuietly(): Promise<void> {
    if (this.#state.kind !== "hidden") return;
    const update = await automaticUpdate().catch(() => null);
    if (update && this.#state.kind === "hidden") this.#show({ kind: "available", update });
  }

  async #download(update: AvailableUpdate): Promise<void> {
    this.#progress.removeAttribute("value");
    this.#show({ kind: "downloading", update });
    try {
      await downloadUpdate();
    } catch (error) {
      this.#show({ kind: "failed", problem: error as UpdateProblem });
      return;
    }
    this.#show({ kind: "downloaded", update });
    // The user may have changed a model in the meantime.
    await this.#whenSafe(() => this.#install(update));
  }

  async #install(update: AvailableUpdate): Promise<void> {
    this.#show({ kind: "installing", update });
    document.body.inert = true;
    try {
      await installUpdate();
    } catch (error) {
      document.body.inert = false;
      this.#show({ kind: "failed", problem: error as UpdateProblem });
    }
  }

  #skip(update: AvailableUpdate): void {
    this.#hide();
    skipUpdate(update.version).catch((error: unknown) => console.error("skipUpdate failed", error));
  }

  #hide(): void {
    this.#show({ kind: "hidden" });
  }

  #show(state: State): void {
    this.#state = state;
    this.#render();
  }

  #render(): void {
    this.#card.hidden = this.#state.kind === "hidden";
    this.#card.replaceChildren(...this.#content(texts[this.#language]));
  }

  #content(t: Texts): HTMLElement[] {
    const u = t.updates;
    const state = this.#state;
    const title = (textContent: string) => element("h2", { textContent });
    const note = (textContent: string) => element("p", { textContent });
    const button = (textContent: string, action: () => void, className = "") => {
      const node = element("button", { type: "button", textContent, className });
      node.addEventListener("click", action);
      return node;
    };
    const buttons = (...nodes: HTMLElement[]) => element("div", { className: "buttons" }, ...nodes);
    const later = button(u.later, () => this.#hide());
    switch (state.kind) {
      case "hidden":
        return [];
      case "checking":
        return [title(u.checking)];
      case "upToDate":
        return [title(u.upToDate), note(u.present(state.version)), buttons(button(t.ok, () => this.#hide()))];
      case "available": {
        const { update } = state;
        const changes = markdownElements(parseMarkdown(update.changes[this.#language]), (url) => void openLink(url));
        return [
          title(u.available(update.version)),
          note(u.present(update.currentVersion)),
          ...(changes.length > 0 ? [element("div", { className: "changes", tabIndex: 0 }, ...changes)] : []),
          buttons(
            button(u.install, () => void this.#whenSafe(() => void this.#download(update)), "primary"),
            later,
            button(u.skip, () => this.#skip(update), "link"),
          ),
        ];
      }
      case "downloading":
        this.#progress.ariaLabel = u.downloading(state.update.version);
        return [title(u.downloading(state.update.version)), this.#progress, note(u.goOnWorking)];
      case "downloaded": {
        const { update } = state;
        const install = button(u.install, () => void this.#whenSafe(() => this.#install(update)), "primary");
        return [title(u.downloaded(update.version)), buttons(install, later)];
      }
      case "installing":
        return [title(u.installing(state.update.version)), element("progress")];
      case "failed":
        return [
          title(u.failed),
          note(u.problem(state.problem)),
          buttons(button(u.releases, () => void openLink(RELEASES)), button(u.close, () => this.#hide())),
        ];
    }
  }
}
