type Child = Node | string;

export function element<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  properties: Partial<HTMLElementTagNameMap[K]> = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

export function byId<T extends Element = HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) throw new Error(`#${id} is missing in index.html`);
  return node as unknown as T;
}

/** Asks a question and gives the index of the chosen answer. `undefined` means dismissed. */
export function ask(message: string, answers: string[]): Promise<number | undefined> {
  const dialog = element("dialog", {}, element("p", { textContent: message }));
  const buttons = answers.map((textContent, i) => {
    const button = element("button", { type: "button", textContent });
    button.addEventListener("click", () => dialog.close(String(i)));
    return button;
  });
  dialog.append(element("div", { className: "buttons" }, ...buttons));
  document.body.append(dialog);
  dialog.showModal();
  buttons.at(-1)?.focus();
  return new Promise((resolve) => {
    dialog.addEventListener("close", () => {
      dialog.remove();
      resolve(dialog.returnValue ? Number(dialog.returnValue) : undefined);
    });
  });
}

/** Shows long texts such as licenses, one below the other. */
export function showTexts(title: string, texts: string[], close: string): void {
  const button = element("button", { type: "button", textContent: close });
  const pages = element("div", { className: "texts", tabIndex: 0 }, ...texts.map((textContent) => element("pre", { textContent })));
  const dialog = element("dialog", { className: "wide" }, element("h2", { textContent: title }), pages, element("div", { className: "buttons" }, button));
  button.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();
}

/** A small button that opens a short explanation next to it. */
export function infoButton(title: string, text: string, label: string): HTMLButtonElement {
  const button = element("button", { type: "button", className: "info", textContent: "i", ariaLabel: label });
  button.addEventListener("click", () => {
    const popover = byId("explanation");
    popover.replaceChildren(element("b", { textContent: title }), element("p", { textContent: text }));
    popover.showPopover();
    const anchor = button.getBoundingClientRect();
    const box = popover.getBoundingClientRect();
    const left = Math.min(anchor.left, window.innerWidth - box.width - 12);
    const below = anchor.bottom + 8;
    const top = below + box.height > window.innerHeight - 12 ? anchor.top - box.height - 8 : below;
    popover.style.left = `${Math.max(12, left)}px`;
    popover.style.top = `${top}px`;
  });
  return button;
}
