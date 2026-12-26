import type { Point, Size } from "./viewport.ts";

/** Enlarges a picture and then moves it. At scale 1 it fills the window exactly. */
export interface Zoom {
  scale: number;
  x: number;
  y: number;
}

export const NO_ZOOM: Zoom = { scale: 1, x: 0, y: 0 };

const MAX_SCALE = 20;
export const ZOOM_STEP = 1.4;
const PER_WHEEL_PX = 0.002;
/** A pinch reaches some web views as wheel events with Ctrl and small steps. */
const PER_PINCH_PX = 0.01;
const PX_PER_LINE = 16;

/** The point under the pointer stays where it is. */
export function zoomedAt({ scale, x, y }: Zoom, factor: number, at: Point, size: Size): Zoom {
  const next = Math.min(MAX_SCALE, Math.max(1, scale * factor));
  const ratio = next / scale;
  return inside({ scale: next, x: at.x - (at.x - x) * ratio, y: at.y - (at.y - y) * ratio }, size);
}

export function panned({ scale, x, y }: Zoom, dx: number, dy: number, size: Size): Zoom {
  return inside({ scale, x: x + dx, y: y + dy }, size);
}

/** Keeps the window filled. */
function inside({ scale, x, y }: Zoom, { width, height }: Size): Zoom {
  const limit = (value: number, length: number) => Math.min(0, Math.max(length * (1 - scale), value));
  return { scale, x: limit(x, width), y: limit(y, height) };
}

/** Reports the wheel and the pinch of a trackpad as factors. */
export function onZoom(target: SVGSVGElement, zoom: (factor: number, at: Point) => void): void {
  const at = (e: MouseEvent): Point => {
    const box = target.getBoundingClientRect();
    return { x: e.clientX - box.left, y: e.clientY - box.top };
  };
  target.addEventListener("wheel", (e) => {
    e.preventDefault();
    const px = e.deltaY * (e.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? 1 : PX_PER_LINE);
    zoom(Math.exp(-px * (e.ctrlKey ? PER_PINCH_PX : PER_WHEEL_PX)), at(e));
  }, { passive: false });
  // WebKit on macOS has its own events for the pinch. `scale` counts from the start of the gesture.
  let last = 1;
  target.addEventListener("gesturestart", (e) => {
    e.preventDefault();
    last = 1;
  });
  target.addEventListener("gesturechange", (e) => {
    e.preventDefault();
    const { scale } = e as MouseEvent & { scale: number };
    zoom(scale / last, at(e as MouseEvent));
    last = scale;
  });
}
