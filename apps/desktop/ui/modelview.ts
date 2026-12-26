import { element } from "./dom.ts";
import type { Variant } from "./model.ts";
import { FROM_ABOVE, FROM_THE_SIDE, drawModel, solidOf } from "./solid.ts";
import type { Camera, Solid } from "./solid.ts";
import type { Texts } from "./texts.ts";

const TURN_PER_PX = 0.008;
const TILT_PER_PX = 0.006;
const TURN_PER_KEY = Math.PI / 36;
/** From slightly below to straight above. */
const TILT_RANGE = [-0.3, Math.PI / 2] as const;

/** What the window and the reports show of the model. */
export interface Look {
  is3d: boolean;
  camera: Camera;
}

export function newLook(is3d: boolean): Look {
  return { is3d, camera: FROM_THE_SIDE };
}

/** The switch between plan and 3D. */
export function lookButtons(t: Texts, is3d: boolean, show: (is3d: boolean) => void): HTMLElement[] {
  return [false, true].map((value) => {
    const button = element("button", { type: "button", textContent: value ? "3D" : t.plan, ariaPressed: String(value === is3d) });
    button.addEventListener("click", () => show(value));
    return button;
  });
}

/** Shows the shaded model. In 3D, the pointer and the arrow keys turn it. */
export class ModelView {
  readonly #svg: SVGSVGElement;
  readonly #look: Look;
  readonly #margin: number;
  #variant: Variant | undefined;
  #solid: Solid | undefined;
  #size: { width: number; height: number } | undefined;

  /** Without a fixed `size`, the model fills the element. Turning changes the camera of `look`. */
  constructor(svg: SVGSVGElement, look: Look, margin: number, size?: { width: number; height: number }) {
    this.#svg = svg;
    this.#look = look;
    this.#margin = margin;
    this.#size = size;
    svg.addEventListener("pointerdown", (e) => {
      if (e.button === 0 && look.is3d) svg.setPointerCapture(e.pointerId);
    });
    svg.addEventListener("pointermove", (e) => {
      if (svg.hasPointerCapture(e.pointerId)) this.#turn(-e.movementX * TURN_PER_PX, e.movementY * TILT_PER_PX);
    });
    svg.addEventListener("dblclick", () => {
      look.camera = FROM_THE_SIDE;
      this.render();
    });
    svg.addEventListener("keydown", (e) => {
      const direction = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
      if (!direction || !look.is3d || e.metaKey || e.ctrlKey || e.altKey) return;
      e.preventDefault();
      this.#turn(direction[0]! * TURN_PER_KEY, direction[1]! * TURN_PER_KEY);
    });
    if (!size) new ResizeObserver(() => this.render()).observe(svg);
  }

  update(variant: Variant): void {
    if (variant !== this.#variant) this.#solid = undefined;
    this.#variant = variant;
    this.render();
  }

  render(): void {
    const { width, height } = this.#size ?? { width: this.#svg.clientWidth, height: this.#svg.clientHeight };
    if (!this.#variant || !width || !height) return;
    this.#solid ??= solidOf(this.#variant);
    const { is3d, camera } = this.#look;
    this.#svg.classList.toggle("turnable", is3d);
    this.#svg.innerHTML = drawModel(this.#solid, is3d ? camera : FROM_ABOVE, { width, height, margin: this.#margin });
  }

  #turn(turn: number, tilt: number): void {
    const { camera } = this.#look;
    const [lowest, highest] = TILT_RANGE;
    this.#look.camera = { ...camera, turn: camera.turn + turn, tilt: Math.min(highest, Math.max(lowest, camera.tilt + tilt)) };
    this.render();
  }
}
