import { ball, drawForms, limb, lump, turned } from "./forms.ts";
import type { Form } from "./forms.ts";
import { loft } from "./solid.ts";
import type { Vector } from "./solid.ts";

/** The animals look to the left and stand on the ground. Lengths in px. */

export function moleBody(): Form[] {
  const fur = ([x]: Vector) => (x < -19.4 ? "signal" : x < -14.6 ? "skin" : "fur");
  return [
    limb([[13, 0, -6, 11, 11], [11.5, 0, 4, 11.4, 11.4], [8, 0, 13, 11, 11], [2.4, 0, 20, 9.6, 9.6], [-4, 0, 24, 7.6, 7.6], [-9.6, 0, 26, 5.2, 5.2], [-14.4, 0, 27.4, 2.9, 2.8], [-18.6, 0, 28.8, 1.7, 1.7], [-20.4, 0, 29.4, 1.6, 1.6], [-21.6, 0, 29.8, 0.5, 0.5]], fur, { rings: 9 }),
  ];
}

export function molePaws(): Form[] {
  return [-1, 1].flatMap((hand) => {
    const near = hand * 11;
    const claws = [-2, -1, 0, 1, 2].map((i) => {
      const spread = near + i * 2.1;
      const reach = 6.4 - Math.abs(i) * 0.8;
      return limb([[-15, spread, 13.6, 1, 1.1], [-15 - reach * 0.6, spread + i * 0.6, 12.6, 0.8, 0.8], [-15 - reach, spread + i, 9.6, 0.15, 0.2]], "model", { rings: 3 });
    });
    return [limb([[2, hand * 7, 13, 2, 2], [-3, hand * 9.4, 14.4, 3.4, 3], [-8, near, 15, 5, 2.8], [-12.4, near, 14.6, 5.8, 2.2], [-15.8, near, 13.4, 4.8, 1.2]], "skin", { rings: 7 }), ...claws];
  });
}

export function cowBody(): Form[] {
  const patches: [Vector, number][] = [[[9, 7, 41], 9.5], [[13.5, 8, 35], 6], [[-9, 8, 37], 6.5], [[-6.5, 9, 30.5], 6], [[25, 4, 32], 5.5], [[22, 5, 27], 4]];
  const hide = (point: Vector) => (patches.some(([center, radius]) => distance(point, center) < radius + 0.7 * Math.sin(point[0] * 0.9 + point[2] * 0.7)) ? "fur" : "model");
  const hoof = ([, , up]: Vector) => (up < 2.6 ? "fur" : "model");
  const foreleg = (near: number, step: number) =>
    limb([[-13, near * 0.9, 34, 1, 1.5], [-13.6, near, 29, 3.4, 4.6], [-14.5, near, 20, 2.6, 3], [-14.6 - step, near, 13, 2, 2.2], [-14.3 - step, near, 8, 1.35, 1.45], [-14.6 - step, near, 3.2, 1.5, 1.6], [-15.4 - step, near, 0, 2, 2.4]], hoof);
  const hindleg = (near: number, step: number) =>
    limb([[18, near * 0.8, 40, 1, 1.5], [17.5, near, 34, 4, 7], [15.5, near, 25, 3.6, 5.6], [18.6 + step, near, 16.5, 2, 2.6], [19 + step, near, 11, 1.45, 1.7], [17.6 + step, near, 3.6, 1.5, 1.6], [16.8 + step, near, 0, 2, 2.4]], hoof);
  return [
    limb([[25.5, 0, 36, 3, 4], [22.5, 0, 34.5, 7.4, 9], [14, 0, 33, 9.4, 11.4], [3, 0, 31.6, 10.6, 12.6], [-7, 0, 32.2, 10, 12], [-14, 0, 34, 8.4, 10.4], [-19, 0, 37, 5.6, 8.4], [-24, 0, 41.4, 3.9, 5.8], [-28, 0, 44.8, 3, 4], [-29.4, 0, 46, 1.6, 2]], hide, { rings: 20 }),
    foreleg(5, 0), foreleg(-5, 2.4), hindleg(5.4, 1), hindleg(-5.4, -2.4),
    ball([10.5, 0.5, 20.5], [5, 4.4, 3.8], "skin"),
    limb([[25.4, 0, 42, 1, 1.2], [28, 0, 39, 0.8, 0.8], [28.6, 0, 28, 0.7, 0.7], [28, 0, 20, 0.7, 0.7]]),
    limb([[28, 0, 21, 0.7, 0.8], [28.2, 0, 17, 1.6, 1.8], [28, 0, 12, 0.4, 0.4]], "fur"),
  ];
}

export function cowHead(): Form[] {
  const coat = ([x, near, up]: Vector) => (x < -40 ? "skin" : Math.abs(near) > 1.4 && x > -37 && up > 39 ? "fur" : "model");
  const ear = (side: number) =>
    limb([[-28.6, side * 2.6, 47, 0.9, 1.1], [-28, side * 5.4, 47.4, 0.8, 2], [-27.6, side * 9, 46, 0.3, 0.4]], "fur", { reference: [0, 0, 1] });
  const horn = (side: number) => limb([[-29.2, side * 1.8, 48.6, 0.9, 0.9], [-29.6, side * 4, 50.6, 0.65, 0.65], [-30.8, side * 4.6, 53, 0.15, 0.15]], "model", { rings: 3 });
  return [
    limb([[-27.4, 0, 47.6, 2, 2.2], [-30, 0, 46, 3.5, 4.1], [-34, 0, 42.8, 3, 3.6], [-38, 0, 39.4, 2.3, 2.6], [-41.5, 0, 36.8, 2.5, 2.5], [-43, 0, 35.8, 1.4, 1.4]], coat, { rings: 12 }),
    ear(1), ear(-1), horn(1), horn(-1),
    limb([[-27.8, 8, 46.4, 0.5, 1.2], [-27.8, 8.4, 43.4, 0.5, 1.2]], "signal", { rings: 2 }),
  ];
}

export function hedgehogBody(): Form[] {
  const leg = (x: number, near: number) => limb([[x, near, 6, 1.6, 1.8], [x - 0.4, near, 2, 1.3, 1.3], [x - 1.4, near, 0.2, 1.4, 1.8]], "skin", { rings: 3 });
  return [
    leg(-8, 4), leg(-5.5, -4), leg(8.5, 4), leg(10.5, -4),
    ball([0, 0, 9.4], [14.5, 7.6, 7.4], "skin"),
    ...spines([0, 0, 10], [14.5, 8, 8], ([x, , up]) => up > -0.12 - 0.25 * x && x > -0.86, [2.6, 0, 0.6]),
  ];
}

export function hedgehogHead(): Form[] {
  const ear = (side: number) => ball([-12.6, side * 4.2, 13], [0.9, 1.6, 2], "skin");
  return [
    limb([[-8, 0, 10, 5.4, 5.8], [-13, 0, 8.8, 4.6, 4.8], [-17, 0, 7, 2.8, 2.8], [-20.6, 0, 6, 1.5, 1.4], [-22, 0, 5.9, 0.4, 0.4]], "skin", { rings: 7 }),
    ball([-22, 0, 6.3], [1.3, 1.3, 1.2], "fur"),
    ear(1), ear(-1),
  ];
}

/** Rolled up. Only the nose looks out. */
export function hedgehogBall(): Form[] {
  return [
    ball([0, 0, 10.6], [10.6, 10, 10.6], "skin"),
    ...spines([0, 0, 10.8], [10.8, 10.2, 10.6], ([x, near, up]) => up > -0.86 && Math.hypot(x + 0.86, near - 0.35, up + 0.36) > 0.42, [0.8, 0, 0.8]),
    limb([[-7.4, 3.6, 7.6, 3, 3], [-10.6, 4.4, 6.6, 2, 2], [-12.8, 5, 6.2, 1.1, 1.1]], "skin"),
    ball([-13.4, 5.2, 6.4], [1.2, 1.2, 1.1], "fur"),
  ];
}

/** One form for each layer of depth, so that the front spines stand out against those behind. */
function spines(center: Vector, size: Vector, hasSpine: (direction: Vector) => boolean, lean: Vector): Form[] {
  const layers = new Map<number, Form>();
  for (const direction of directions(420)) {
    if (direction[1] < -0.5 || !hasSpine(direction)) continue;
    const at = (out: number, along: number): Vector => [0, 1, 2].map((axis) => center[axis]! + direction[axis]! * (size[axis]! + out) + lean[axis]! * along) as unknown as Vector;
    const ring = (middle: Vector, radius: number) =>
      [0, 1, 2, 3].map((corner): Vector => [middle[0] + radius * Math.cos(corner * 1.57), middle[1] + radius * 0.4 * Math.cos(corner * 1.57), middle[2] + radius * Math.sin(corner * 1.57)]);
    const spine = loft([ring(at(-1, 0), 0.95), ring(at(1.8, 0.45), 0.6), ring(at(4, 1), 0.06)], (part) => (part === 1 ? "fur" : "sail"));
    const layer = Math.floor(direction[1] * 5);
    layers.set(layer, [...(layers.get(layer) ?? []), ...spine]);
  }
  return [...layers.values()];
}

/** Climbs upwards. `clockwise` in radians. */
export function snail(clockwise: number): string {
  const turns = 2.4;
  const shell = Array.from({ length: 26 }, (_, i) => {
    const share = i / 25;
    const angle = -0.5 + turns * 2 * Math.PI * (1 - share);
    const radius = 0.35 + 3.5 * share ** 1.5;
    const thick = 0.35 + 1.75 * share ** 1.3;
    return [1.6 + radius * Math.cos(angle), 1.6 * (1 - share), 5.9 + radius * Math.sin(angle), thick, thick] as const;
  });
  const horn = (near: number, reach: number) => limb([[-7.6, near * 0.5, 4.4, 0.4, 0.4], [-8.6 - reach, near, 7.4, 0.22, 0.22], [-8.8 - reach, near, 7.9, 0.45, 0.45]], "skin", { rings: 3 });
  const forms = [
    limb([[9.6, 0, 0.3, 0.4, 0.2], [6, 0, 0.8, 1.4, 0.8], [0, 0, 1.2, 1.9, 1.2], [-4.4, 0, 1.6, 1.8, 1.5], [-6.8, 0, 3.2, 1.4, 1.4], [-8.2, 0, 4.4, 1, 1], [-9, 0, 4.6, 0.3, 0.3]], "skin"),
    horn(0.9, 0.4), horn(-0.9, 1.4),
    limb(shell, "sail", { rings: 2 }),
  ];
  return drawForms(forms.map((form) => turned(form, clockwise)), { isFolded: true, tilt: 0.05 });
}

/** Evenly spread over all directions. */
function directions(count: number): Vector[] {
  return Array.from({ length: count }, (_, i) => {
    const up = 1 - (2 * (i + 0.5)) / count;
    const angle = i * Math.PI * (3 - Math.sqrt(5));
    return [Math.cos(angle) * Math.sqrt(1 - up ** 2), Math.sin(angle) * Math.sqrt(1 - up ** 2), up];
  });
}

/** The surface of wool with that many curls. */
function fleece(curls: number, depth: number): (direction: Vector) => number {
  const centers = directions(curls);
  const size = 5 / curls;
  return (direction) => {
    const nearest = Math.min(...centers.map((center) => distance(center, direction) ** 2));
    return 1 + depth * Math.sqrt(Math.max(0, 1 - nearest / size));
  };
}

export function sheepBody(): Form[] {
  const leg = (x: number, near: number) => limb([[x, near, 14, 1.8, 2.2], [x + 0.3, near, 7, 1.15, 1.2], [x, near, 2.4, 1.1, 1.2], [x - 0.6, near, 0, 1.4, 1.7]], "fur", { rings: 4 });
  return [
    leg(-8.6, 3.6), leg(-6, -3.6), leg(9.4, 3.6), leg(12, -3.6),
    lump([1, 0, 20.4], fleece(70, 0.1), [16, 8.8, 9.4], "cloud", 44, 88),
    lump([17.2, 0, 19.6], fleece(14, 0.14), [2.4, 2.2, 4.4], "cloud"),
  ];
}

export function sheepHead(): Form[] {
  return [
    lump([-14.4, 0, 18], fleece(30, 0.12), [5.6, 5.2, 6], "cloud", 30, 60),
    limb([[-16, 0, 15.4, 3.4, 3.4], [-19, 0, 10.6, 3, 3.1], [-21, 0, 6, 2.1, 2.2], [-22, 0, 3.4, 1.9, 1.7], [-22.3, 0, 2.4, 0.8, 0.8]], "fur", { rings: 8 }),
  ];
}

export function sheepEar(): Form[] {
  return [limb([[-16.4, 3, 15.4, 0.8, 1], [-14, 5.4, 14.2, 0.7, 1.8], [-10.4, 7, 12.4, 0.3, 0.4]], "fur", { reference: [0, 1, 0] })];
}

/** `turn` and `tilt` as seen by the eye. The bird flies to the left. */
export function swallow(turn: number, tilt: number): string {
  const wing = (side: number) =>
    limb([[-2.5, side, 0.4, 0.8, 2.4], [-4.6, side * 5, 2, 0.6, 2.3], [-2.4, side * 10.5, 2.6, 0.4, 1.7], [3.5, side * 16, 1.6, 0.25, 0.9], [8, side * 18.5, 0.8, 0.1, 0.1]], "plumage", { reference: [0, 0, 1] });
  const feather = (side: number) =>
    limb([[4.5, side * 0.5, 0, 0.4, 1], [9, side * 1.3, 0, 0.25, 0.7], [16, side * 3.8, 0, 0.08, 0.1]], "plumage", { reference: [0, 0, 1], rings: 3 });
  const body = limb([[-10.6, 0, 0, 0.1, 0.1], [-9, 0, 0, 0.7, 0.7], [-7, 0, 0.2, 1.9, 1.8], [-3, 0, 0, 2.3, 2.2], [2, 0, 0, 1.6, 1.5], [6.5, 0, 0, 0.6, 0.6]], ([x, , up]) => (x < -5.6 && x > -9.4 && up < 0.7 ? "signal" : up < -0.6 ? "model" : "plumage"));
  return drawForms([wing(1), wing(-1), feather(1), feather(-1), body], { turn, tilt });
}

function distance(a: Vector, b: Vector): number {
  return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
}
