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
  | { kind: "available" | "postponed" | "downloading" | "downloaded" | "installing"; update: AvailableUpdate }
  | { kind: "failed"; problem: UpdateProblem };

/** Runs the action as soon as no model has unsaved changes. Does not run it if the user wants to go on working. */
type WhenSafe = (action: () => void | Promise<void>) => Promise<void>;

/** The card over the top right of the main window that tells about new versions and installs them. */
export class UpdateCard {
  readonly #card = element("section", { className: "update-card", role: "status", hidden: true });
  /** Opens the card again after "Later". */
  readonly reminder = element("button", { type: "button", id: "update-reminder", hidden: true });
  readonly #progress = element("progress", { max: 100 });
  readonly #whenSafe: WhenSafe;
  #language: Language;
  #state: State = { kind: "hidden" };

  constructor(settings: Settings, whenSafe: WhenSafe) {
    this.#language = languageOf(settings);
    this.#whenSafe = whenSafe;
    document.body.append(this.#card);
    this.reminder.addEventListener("click", () => {
      if (this.#state.kind === "postponed") this.#show({ kind: "available", update: this.#state.update });
    });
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

  /** Always answers, also without an update. */
  async check(): Promise<void> {
    const { kind } = this.#state;
    if (kind === "checking" || kind === "downloading" || kind === "downloaded" || kind === "installing") return;
    this.#card.classList.remove("unasked");
    this.#show({ kind: "checking" });
    try {
      const update = await findUpdate();
      this.#show(update ? { kind: "available", update } : { kind: "upToDate", version: (await loadAbout()).version });
    } catch (error) {
      this.#show({ kind: "failed", problem: error as UpdateProblem });
    }
  }

  async #checkQuietly(): Promise<void> {
    if (this.#state.kind !== "hidden") return;
    const update = await automaticUpdate().catch(() => null);
    if (!update || this.#state.kind !== "hidden") return;
    this.#card.classList.add("unasked");
    this.#show({ kind: "available", update });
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
    const t = texts[this.#language];
    const state = this.#state;
    const isPostponed = state.kind === "postponed";
    this.reminder.hidden = !isPostponed;
    if (isPostponed) this.reminder.textContent = t.updates.reminder(state.update.version);
    this.#card.hidden = isPostponed || state.kind === "hidden";
    this.#card.classList.toggle("busy", ["checking", "downloading", "installing"].includes(state.kind));
    this.#card.replaceChildren(...this.#content(t));
  }

  #content(t: Texts): HTMLElement[] {
    const u = t.updates;
    const state = this.#state;
    const button = (textContent: string, action: () => void, className = "") => {
      const node = element("button", { type: "button", textContent, className });
      node.addEventListener("click", action);
      return node;
    };
    const header = (title: string, hint: string, close?: () => void) => {
      const icon = element("span", { className: "update-icon" }, element("img", { src: "icon.svg", alt: "" }));
      const text = element("div", {}, element("h2", { textContent: title }), element("p", { textContent: hint }));
      const cross = close && button("×", close, "icon");
      if (cross) cross.title = cross.ariaLabel = u.close;
      return element("header", {}, icon, text, ...(cross ? [cross] : []));
    };
    const footer = (...nodes: HTMLElement[]) => element("footer", {}, ...nodes);
    const hide = () => this.#hide();
    switch (state.kind) {
      case "hidden":
      case "postponed":
        return [];
      case "checking":
        return [header(u.checking, u.source), footer(element("progress"))];
      case "upToDate":
        return [header(u.upToDate, u.present(state.version), hide), footer(button(t.ok, hide, "primary"))];
      case "available": {
        const { update } = state;
        const postpone = () => this.#show({ kind: "postponed", update });
        const changes = markdownElements(parseMarkdown(update.changes[this.#language]), (url) => void openLink(url));
        const skip = button(u.skip, () => this.#skip(update), "skip");
        skip.title = u.skipHint;
        return [
          header(u.available(update.version), u.present(update.currentVersion), postpone),
          ...(changes.length > 0
            ? [element("div", { className: "changes", tabIndex: 0 }, element("h3", { textContent: u.changes }), ...changes)]
            : []),
          footer(
            skip,
            button(u.later, postpone),
            button(u.install, () => void this.#whenSafe(() => void this.#download(update)), "primary"),
          ),
        ];
      }
      case "downloading": {
        const title = u.downloading(state.update.version);
        this.#progress.ariaLabel = title;
        return [header(title, u.goOnWorking), footer(this.#progress)];
      }
      case "downloaded": {
        const { update } = state;
        const postpone = () => this.#show({ kind: "postponed", update });
        const install = button(u.install, () => void this.#whenSafe(() => this.#install(update)), "primary");
        return [header(u.downloaded(update.version), u.present(update.currentVersion), postpone), footer(button(u.later, postpone), install)];
      }
      case "installing":
        return [header(u.installing(state.update.version), u.restarting), footer(element("progress"))];
      case "failed":
        return [
          header(u.failed, u.problem(state.problem), hide),
          footer(button(u.releases, () => void openLink(RELEASES)), button(u.close, hide, "primary")),
        ];
    }
  }
}
