import { fillOf, loft, normalOf } from "./solid.ts";
import type { Face, Vector } from "./solid.ts";

/** Solids for the scenes after a crash. Lengths in px: to the right, towards the eye and up. */
export type Form = Face[];

/** A point on the axis of a limb with half its size towards the eye and across. */
export type Joint = readonly [x: number, near: number, up: number, deep: number, wide: number];

export interface View {
  /** Radians around the vertical axis. */
  turn?: number;
  /** Radians. 0 looks from the side, more from above. */
  tilt?: number;
  /** For forms with lumps that hide parts of themselves. Needs many more paths. */
  isFolded?: boolean;
}

type ToneOf = string | ((point: Vector) => string);

const USUAL_TILT = 0.14;

/** A rounded body along a smooth line through the joints. `reference` is the direction of `deep`. */
export function limb(joints: Joint[], tone: ToneOf = "model", { rings = 5, reference = [0, 1, 0] as Vector } = {}): Form {
  const line = smooth(joints, rings);
  const around = Math.round(Math.min(44, 10 + 3 * Math.max(...joints.map((joint) => joint[4]))));
  const sections = line.map((joint, i) => {
    const before = line[Math.max(0, i - 1)]!;
    const after = line[Math.min(line.length - 1, i + 1)]!;
    const along = unit([after[0] - before[0], after[1] - before[1], after[2] - before[2]]);
    const wide = unit(cross(along, reference));
    const deep = cross(wide, along);
    return Array.from({ length: around }, (_, step): Vector => {
      const angle = (2 * Math.PI * step) / around;
      const [d, w] = [Math.sin(angle) * joint[3], Math.cos(angle) * joint[4]];
      return [joint[0] + deep[0] * d + wide[0] * w, joint[1] + deep[1] * d + wide[1] * w, joint[2] + deep[2] * d + wide[2] * w];
    });
  });
  return toned(loft(sections), tone);
}

export function ball([x, near, up]: Vector, [across, deep, high]: Vector, tone: ToneOf = "model"): Form {
  return lump([x, near, up], () => 1, [across, deep, high], tone);
}

/** A closed body around a center. `radius` gives the distance of its surface for each direction. */
export function lump([x, near, up]: Vector, radius: (direction: Vector) => number, [a, b, c]: Vector = [1, 1, 1], tone: ToneOf = "model", rings = 14, around = 28): Form {
  const sections = Array.from({ length: rings + 1 }, (_, i) => {
    const height = Math.PI * Math.min(0.998, Math.max(0.002, i / rings));
    return Array.from({ length: around }, (_, step): Vector => {
      const angle = (2 * Math.PI * step) / around;
      const direction: Vector = [Math.sin(height) * Math.cos(angle), Math.sin(height) * Math.sin(angle), Math.cos(height)];
      const r = radius(direction);
      return [x + direction[0] * r * a, near + direction[1] * r * b, up + direction[2] * r * c];
    });
  });
  return toned(loft(sections), tone);
}

/** The other way round from left to right. */
export function mirrored(form: Form): Form {
  return form.map((face) => ({ ...face, corners: face.corners.map(([x, near, up]): Vector => [-x, near, up]).reverse() }));
}

/** Around the origin, in the plane of the picture. Turned before drawing, so that the light stays where it is. */
export function turned(form: Form, clockwise: number): Form {
  const [sin, cos] = [Math.sin(clockwise), Math.cos(clockwise)];
  return form.map((face) => ({ ...face, corners: face.corners.map(([x, near, up]): Vector => [x * cos + up * sin, near, up * cos - x * sin]) }));
}

/** Draws the forms from back to front, each with an outline, in the light of the model. */
export function drawForms(forms: Form[], { turn = 0, tilt = USUAL_TILT, isFolded = false }: View = {}): string {
  const [sinTurn, cosTurn, sinTilt, cosTilt] = [Math.sin(turn), Math.cos(turn), Math.sin(tilt), Math.cos(tilt)];
  const seen = ([x, near, up]: Vector): Vector => {
    const depth = x * sinTurn + near * cosTurn;
    return [x * cosTurn - near * sinTurn, depth * sinTilt - up * cosTilt, depth * cosTilt + up * sinTilt];
  };
  return forms
    .map((form) => form.map(({ corners, tone }) => ({ tone, corners: corners.map(seen) })))
    .map((faces) => ({ faces: faces.map((face) => ({ ...face, depth: depthOf(face) })), depth: mean(faces.map(depthOf)) }))
    .sort((a, b) => a.depth - b.depth)
    .map(({ faces }) => {
      const runs: { fill: string; d: string }[] = [];
      for (const { corners, tone } of faces.sort((a, b) => a.depth - b.depth)) {
        const normal = normalOf(corners);
        if (normal[2] <= 0) continue;
        const fill = fillOf(tone, normal);
        const d = `M${corners.map(([x, y]) => `${round(x)} ${round(y)}`).join("L")}Z`;
        const same = isFolded ? runs.at(-1) : runs.find((run) => run.fill === fill);
        if (same?.fill === fill) same.d += d;
        else runs.push({ fill, d });
      }
      const outline = `<path class="model-outline" d="${runs.map(({ d }) => d).join("")}"/>`;
      return outline + runs.map(({ fill, d }) => `<path class="model-shade" fill="${fill}" stroke="${fill}" d="${d}"/>`).join("");
    })
    .join("");
}

function depthOf({ corners }: Face): number {
  return mean(corners.map((corner) => corner[2]));
}

function toned(faces: Face[], tone: ToneOf): Form {
  if (typeof tone === "string") return faces.map((face) => ({ ...face, tone }));
  const middle = ({ corners }: Face): Vector => [mean(corners.map((c) => c[0])), mean(corners.map((c) => c[1])), mean(corners.map((c) => c[2]))];
  return faces.map((face) => ({ ...face, tone: tone(middle(face)) }));
}

/** A Catmull-Rom curve through the joints. */
function smooth(joints: Joint[], rings: number): Joint[] {
  const line = joints.slice(1).flatMap((to, i) => {
    const from = joints[i]!;
    const [before, after] = [joints[i - 1] ?? from, joints[i + 2] ?? to];
    return Array.from({ length: rings }, (_, step) => {
      const t = step / rings;
      return from.map((p1, axis) => {
        const [p0, p2, p3] = [before[axis]!, to[axis]!, after[axis]!];
        const value = 0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t ** 2 + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3);
        return axis > 2 ? Math.max(0.05, value) : value;
      }) as unknown as Joint;
    });
  });
  return [...line, joints.at(-1)!];
}

function cross(a: Vector, b: Vector): Vector {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}

function unit(v: Vector): Vector {
  const length = Math.hypot(...v) || 1;
  return [v[0] / length, v[1] / length, v[2] / length];
}

function mean(values: number[]): number {
  return values.reduce((sum, value) => sum + value, 0) / values.length;
}

function round(value: number): number {
  return Math.round(value * 100) / 100;
}
