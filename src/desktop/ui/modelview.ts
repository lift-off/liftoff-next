import { element } from "./dom.ts";
import type { Variant } from "./model.ts";
import { FROM_ABOVE, FROM_THE_SIDE, drawModel, solidOf } from "./solid.ts";
import type { Camera, Solid } from "./solid.ts";
import type { Texts } from "./texts.ts";
import type { Size } from "./viewport.ts";
import { NO_ZOOM, onZoom, panned, zoomedAt } from "./zoom.ts";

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
  readonly #fixedSize: Size | undefined;
  #zoom = NO_ZOOM;

  /** Without a fixed `size`, the model fills the element and can be zoomed. Turning changes the camera of `look`. */
  constructor(svg: SVGSVGElement, look: Look, margin: number, size?: Size) {
    this.#svg = svg;
    this.#look = look;
    this.#margin = margin;
    this.#fixedSize = size;
    svg.addEventListener("pointerdown", (e) => {
      if (e.button === 0 && look.is3d) svg.setPointerCapture(e.pointerId);
    });
    svg.addEventListener("pointermove", (e) => {
      if (!svg.hasPointerCapture(e.pointerId)) return;
      if (!e.shiftKey) this.#turn(-e.movementX * TURN_PER_PX, e.movementY * TILT_PER_PX);
      else this.#zoom = panned(this.#zoom, e.movementX, e.movementY, this.#size);
      this.render();
    });
    svg.addEventListener("dblclick", () => {
      look.camera = FROM_THE_SIDE;
      this.resetZoom();
    });
    svg.addEventListener("keydown", (e) => {
      const direction = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
      if (!direction || !look.is3d || e.metaKey || e.ctrlKey || e.altKey) return;
      e.preventDefault();
      this.#turn(direction[0]! * TURN_PER_KEY, direction[1]! * TURN_PER_KEY);
      this.render();
    });
    if (size) return;
    onZoom(svg, (factor, at) => this.zoom(factor, at));
    new ResizeObserver(() => this.render()).observe(svg);
  }

  /** Without a point, the middle stays where it is. */
  zoom(factor: number, at = { x: this.#size.width / 2, y: this.#size.height / 2 }): void {
    this.#zoom = zoomedAt(this.#zoom, factor, at, this.#size);
    this.render();
  }

  resetZoom(): void {
    this.#zoom = NO_ZOOM;
    this.render();
  }

  get #size(): Size {
    return this.#fixedSize ?? { width: this.#svg.clientWidth, height: this.#svg.clientHeight };
  }

  update(variant: Variant): void {
    if (variant !== this.#variant) this.#solid = undefined;
    this.#variant = variant;
    this.render();
  }

  render(): void {
    const { width, height } = this.#size;
    if (!this.#variant || !width || !height) return;
    this.#solid ??= solidOf(this.#variant);
    const { is3d, camera } = this.#look;
    this.#svg.classList.toggle("turnable", is3d);
    this.#svg.innerHTML = drawModel(this.#solid, is3d ? camera : FROM_ABOVE, { width, height, margin: this.#margin, zoom: this.#zoom });
  }

  #turn(turn: number, tilt: number): void {
    const { camera } = this.#look;
    const [lowest, highest] = TILT_RANGE;
    this.#look.camera = { ...camera, turn: camera.turn + turn, tilt: Math.min(highest, Math.max(lowest, camera.tilt + tilt)) };
  }
}
