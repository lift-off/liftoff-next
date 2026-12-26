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
