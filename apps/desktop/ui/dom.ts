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
