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
export function ask(message: string, answers: string[], layout: "row" | "column" = "row"): Promise<number | undefined> {
  const dialog = element("dialog", {}, element("p", { textContent: message }));
  const buttons = answers.map((textContent, i) => {
    const button = element("button", { type: "button", textContent });
    button.addEventListener("click", () => dialog.close(String(i)));
    return button;
  });
  dialog.append(element("div", { className: `buttons ${layout}` }, ...buttons));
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

/** Asks for one line of text. `undefined` means canceled or empty. */
export function askText(title: string, value: string, answers: { cancel: string; ok: string }): Promise<string | undefined> {
  const input = element("input", { type: "text", value, maxLength: 80, autocomplete: "off", spellcheck: false, ariaLabel: title });
  const cancel = element("button", { type: "button", textContent: answers.cancel });
  const form = element(
    "form",
    { method: "dialog" },
    element("p", { textContent: title }),
    input,
    element("div", { className: "buttons" }, cancel, element("button", { className: "primary", textContent: answers.ok })),
  );
  const dialog = element("dialog", { className: "text-question" }, form);
  let text: string | undefined;
  form.addEventListener("submit", () => (text = input.value.trim() || undefined));
  cancel.addEventListener("click", () => dialog.close());
  document.body.append(dialog);
  dialog.showModal();
  input.select();
  return new Promise((resolve) => {
    dialog.addEventListener("close", () => {
      dialog.remove();
      resolve(text);
    });
  });
}

export interface MenuItem {
  label: string;
  action(): void;
}

/** Opens a small menu at a point of the window. A click elsewhere or Escape closes it. */
export function showContextMenu(x: number, y: number, items: MenuItem[]): void {
  // An automatic popover would close when the user releases the right button.
  const menu = element("div", { className: "context-menu", popover: "manual", role: "menu" });
  const closing = new AbortController();
  const close = () => {
    closing.abort();
    menu.remove();
  };
  const buttons = items.map(({ label, action }) => {
    const button = element("button", { type: "button", role: "menuitem", textContent: label });
    button.addEventListener("click", () => {
      close();
      action();
    });
    return button;
  });
  menu.append(...buttons);
  menu.addEventListener("keydown", (e) => {
    if (e.key === "Escape" || e.key === "Tab") close();
    const direction = { ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (!direction) return;
    e.preventDefault();
    const index = buttons.findIndex((button) => button === document.activeElement);
    buttons.at((index + direction) % buttons.length)!.focus();
  });
  const { signal } = closing;
  document.addEventListener("pointerdown", (e) => menu.contains(e.target as Node) || close(), { signal, capture: true });
  window.addEventListener("blur", close, { signal });
  document.body.append(menu);
  menu.showPopover();
  menu.style.left = `${Math.max(8, Math.min(x, window.innerWidth - menu.offsetWidth - 8))}px`;
  menu.style.top = `${Math.max(8, Math.min(y, window.innerHeight - menu.offsetHeight - 8))}px`;
  buttons[0]?.focus();
}
