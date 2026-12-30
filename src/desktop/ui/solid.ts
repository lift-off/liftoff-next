import { sectionsOf, valueAt } from "./model.ts";
import type { Section, Surface, Variant } from "./model.ts";
import { surfaceOffsetMm } from "./viewport.ts";
import { NO_ZOOM } from "./zoom.ts";
import type { Zoom } from "./zoom.ts";

/** Spanwise to the right, back and up from the leading edge of the wing root. */
export type Vector = readonly [number, number, number];

/** The corners run around the face so that `normalOf` points out of the solid. */
export interface Face {
  corners: Vector[];
  /** Names the colors `--<tone>-light` and `--<tone>-dark`. */
  tone: string;
}

/** The model as closed parts. The fuselage, the vertical tail and the dihedral of the wing are assumed. */
export interface Solid {
  parts: Face[][];
  noseMm: number;
  endMm: number;
  /** The model turns around this point behind the wing root. */
  pivotMm: number;
  spanMm: number;
}

/** Angles in radians. */
export interface Camera {
  turn: number;
  /** 0 looks from behind, a quarter turn from above. */
  tilt: number;
  isPerspective: boolean;
}

/** Where the leading edge of the wing root lies. */
interface Placement {
  x: number;
  y: number;
  pxPerMm: number;
}

export interface Frame {
  width: number;
  height: number;
  margin: number;
  zoom?: Zoom;
}

export const FROM_ABOVE: Camera = { turn: 0, tilt: Math.PI / 2, isPerspective: false };
export const FROM_THE_SIDE: Camera = { turn: 2.55, tilt: 0.5, isPerspective: true };

const ASSUMED_DIHEDRAL = 0.045;
const USUAL_THICKNESS = 0.09;
const TAIL_THICKNESS = 0.08;
const CAMBER = 0.02;
const CHORD_STEPS = 9;
const FUSELAGE_STEPS = 14;
const EYE_DISTANCE_IN_SPANS = 1.6;
const LIGHT: Vector = [-0.45, -0.5, 0.74];
const AMBIENT_LIGHT = 0.3;
const SHADES = 12;

export function solidOf(variant: Variant): Solid {
  const root = variant.wing.sections[0]!;
  const tail = variant.horizontalTail;
  const tailMm = tail?.distanceFromWingMm ?? 4 * root.chordMm;
  const tailChordMm = tail?.sections[0]?.chordMm ?? root.chordMm / 2;
  const halfWidth = Math.max(18, tailMm * 0.044);
  const halfHeight = halfWidth * 1.25;
  const noseMm = -tailMm * 0.3;
  const endMm = tailMm + tailChordMm * 1.15;

  const parts = [fuselage(noseMm, endMm, root.chordMm, tailMm, halfWidth, halfHeight)];
  for (const side of [-1, 1]) {
    parts.push(lifting(variant, "wing", side, halfHeight * 0.45, halfWidth * 0.8));
    if (tail) parts.push(lifting(variant, "horizontalTail", side, halfHeight * 0.2, halfWidth * 0.12));
  }
  if (variant.vTailOpeningAngleDegrees === undefined) parts.push(verticalTail(tailMm, tailChordMm, halfHeight));
  return { parts, noseMm, endMm, pivotMm: tailMm * 0.3, spanMm: 2 * variant.wing.sections.at(-1)!.positionMm };
}

function lifting(variant: Variant, surface: Surface, side: number, heightMm: number, startMm: number): Face[] {
  const sections = sectionsOf(variant, surface);
  const offsetMm = surfaceOffsetMm(variant, surface);
  const isWing = surface === "wing";
  const at = (positionMm: number, value: (s: Section) => number | undefined) => valueAt(sections, positionMm, value);
  const raise = isWing ? 0 : tailDihedral(variant);
  // The root lies inside the fuselage.
  const positions = [startMm, ...sections.map((s) => s.positionMm).filter((mm) => mm > startMm)];
  const rings = positions.map((mm) => {
    const chord = at(mm, (s) => s.chordMm)!;
    const front = offsetMm + at(mm, (s) => s.sweepOffsetMm)!;
    const thickness = isWing ? (at(mm, (s) => s.thicknessPercent) ?? USUAL_THICKNESS * 100) / 100 : TAIL_THICKNESS;
    const up = heightMm + (isWing ? mm * ASSUMED_DIHEDRAL : 0);
    return airfoil(thickness, isWing ? CAMBER : 0).map(([x, y]): Vector => {
      const above = y * chord;
      const out = mm * Math.cos(raise) - above * Math.sin(raise);
      return [side * out, front + x * chord, up + mm * Math.sin(raise) + above * Math.cos(raise)];
    });
  });
  return loft(rings);
}

/** Between each half and the horizontal, in radians. */
function tailDihedral({ vTailOpeningAngleDegrees = 180 }: Variant): number {
  return ((180 - vTailOpeningAngleDegrees) / 2) * (Math.PI / 180);
}

function fuselage(noseMm: number, endMm: number, rootChordMm: number, tailMm: number, halfWidth: number, halfHeight: number): Face[] {
  const stations: [number, number][] = [
    [noseMm, 0.02],
    [noseMm * 0.965, 0.24],
    [noseMm * 0.88, 0.5],
    [noseMm * 0.74, 0.76],
    [noseMm * 0.55, 0.94],
    [noseMm * 0.32, 1],
    [0, 1],
    [rootChordMm * 0.5, 0.9],
    [rootChordMm, 0.66],
    [rootChordMm * 1.5, 0.45],
    [Math.max(rootChordMm * 1.6, tailMm * 0.7), 0.3],
    [endMm, 0.2],
  ];
  const rings = stations.map(([y, size]) =>
    Array.from({ length: FUSELAGE_STEPS }, (_, i): Vector => {
      const angle = (2 * Math.PI * (i + 0.5)) / FUSELAGE_STEPS;
      return [Math.sin(angle) * halfWidth * size, y, Math.cos(angle) * halfHeight * size];
    }),
  );
  const isCanopy = (station: number, step: number) => station >= 3 && station <= 5 && (step < 2 || step > FUSELAGE_STEPS - 4);
  return loft(rings, (station, step) => (isCanopy(station, step) ? "canopy" : "model"));
}

function verticalTail(tailMm: number, chordMm: number, halfHeight: number): Face[] {
  const ring = (chord: number, front: number, up: number) =>
    airfoil(TAIL_THICKNESS, 0).map(([x, y]): Vector => [y * chord, tailMm + front + x * chord, up]);
  const bottom = halfHeight * 0.15;
  return loft([ring(chordMm * 1.12, chordMm * 0.05, bottom), ring(chordMm * 0.7, chordMm * 0.47, bottom + chordMm * 1.75)]);
}

/** Thickness by the NACA four-digit formula with a closed trailing edge. The real airfoil would look the same at this size. */
export function airfoil(thickness: number, camber: number): [number, number][] {
  const xs = Array.from({ length: CHORD_STEPS + 1 }, (_, i) => (1 - Math.cos((Math.PI * i) / CHORD_STEPS)) / 2);
  const point = (x: number, side: number): [number, number] => {
    const half = 5 * thickness * (0.2969 * Math.sqrt(x) - 0.126 * x - 0.3516 * x ** 2 + 0.2843 * x ** 3 - 0.1036 * x ** 4);
    return [x, 4 * camber * x * (1 - x) + side * half];
  };
  return [...xs.map((x) => point(x, 1)).reverse(), ...xs.slice(1, -1).map((x) => point(x, -1))];
}

/** Joins the rings and closes both ends. */
export function loft(rings: Vector[][], toneOf: (ring: number, step: number) => string = () => "model"): Face[] {
  const faces: Face[] = [
    { corners: [...rings[0]!].reverse(), tone: toneOf(0, 0) },
    { corners: rings.at(-1)!, tone: toneOf(rings.length - 1, 0) },
  ];
  rings.slice(1).forEach((ring, i) => {
    const before = rings[i]!;
    ring.forEach((_, j) => {
      const next = (j + 1) % ring.length;
      faces.push({ corners: [before[j]!, before[next]!, ring[next]!, ring[j]!], tone: toneOf(i + 1, j) });
    });
  });
  const volume = faces.reduce((sum, { corners }) => sum + dot(corners[0]!, normalOf(corners)), 0);
  return volume > 0 ? faces : faces.map((face) => ({ ...face, corners: [...face.corners].reverse() }));
}

/** The shaded model as SVG paths, either at a place or as large as fits in a frame. */
export function drawModel(solid: Solid, camera: Camera, place: Placement | Frame): string {
  const eyeMm = camera.isPerspective ? solid.spanMm * EYE_DISTANCE_IN_SPANS : Infinity;
  const turned = turner(solid, camera);
  const flat = (v: Vector): [number, number] => {
    const size = eyeMm === Infinity ? 1 : eyeMm / (eyeMm - v[2]);
    return [v[0] * size, v[1] * size];
  };
  const parts = solid.parts.map((faces) => faces.map((face) => ({ ...face, corners: face.corners.map(turned) })));
  const axis = [solid.noseMm * 1.12, solid.endMm - solid.noseMm * 0.12].map((mm) => flat(turned([0, mm, 0])));
  const { x, y, pxPerMm } =
    "pxPerMm" in place ? place : placementIn(place, [...axis, ...parts.flat().flatMap(({ corners }) => corners.map(flat))]);
  const path = (points: [number, number][]) =>
    `M${points.map(([px, py]) => `${round(x + px * pxPerMm)} ${round(y + py * pxPerMm)}`).join("L")}`;

  const drawn = parts
    .map((faces) => ({ faces, depth: meanDepth(faces) }))
    .sort((a, b) => a.depth - b.depth)
    .map(({ faces }) => {
      const shades = new Map<string, string>();
      for (const { corners, tone } of faces) {
        const normal = normalOf(corners);
        const length = Math.hypot(...normal);
        const [px, py, pz] = corners[0]!;
        const towardsEye: Vector = eyeMm === Infinity ? [0, 0, 1] : [-px, -py, eyeMm - pz];
        if (length === 0 || dot(normal, towardsEye) <= 0) continue;
        const fill = fillOf(tone, normal);
        shades.set(fill, `${shades.get(fill) ?? ""}${path(corners.map(flat))}Z`);
      }
      const outline = `<path class="model-outline" d="${[...shades.values()].join("")}"/>`;
      return outline + [...shades].map(([fill, d]) => `<path class="model-shade" fill="${fill}" stroke="${fill}" d="${d}"/>`).join("");
    });
  return `${drawn.join("")}<path class="center" d="${path(axis)}"/>`;
}

/** The same light for everything that Liftoff draws as a solid. `normal` points right, down and towards the eye. */
export function fillOf(tone: string, normal: Vector): string {
  const light = Math.min(1, AMBIENT_LIGHT + (1 - AMBIENT_LIGHT) * Math.max(0, dot(normal, LIGHT) / Math.hypot(...normal)));
  return `color-mix(in srgb, var(--${tone}-light) ${Math.round((Math.round(light * SHADES) / SHADES) * 100)}%, var(--${tone}-dark))`;
}

/** Turns the model in front of the camera: right, down and towards the eye. */
function turner({ pivotMm }: Solid, { turn, tilt, isPerspective }: Camera): (v: Vector) => Vector {
  const [sinTurn, cosTurn, sinTilt, cosTilt] = [Math.sin(turn), Math.cos(turn), Math.sin(tilt), Math.cos(tilt)];
  const pivot = isPerspective ? pivotMm : 0;
  return ([right, back, up]) => {
    const behind = back - pivot;
    const depth = right * sinTurn + behind * cosTurn;
    return [right * cosTurn - behind * sinTurn, depth * sinTilt - up * cosTilt, depth * cosTilt + up * sinTilt];
  };
}

function placementIn({ width, height, margin, zoom = NO_ZOOM }: Frame, points: [number, number][]): Placement {
  const [xs, ys] = [points.map(([x]) => x), points.map(([, y]) => y)];
  const [left, right, top, bottom] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const pxPerMm = Math.min((width - 2 * margin) / (right - left), (height - 2 * margin) / (bottom - top));
  return {
    x: zoom.x + (width / 2 - ((left + right) / 2) * pxPerMm) * zoom.scale,
    y: zoom.y + (height / 2 - ((top + bottom) / 2) * pxPerMm) * zoom.scale,
    pxPerMm: pxPerMm * zoom.scale,
  };
}

function meanDepth(faces: Face[]): number {
  const depths = faces.flatMap(({ corners }) => corners.map((corner) => corner[2]));
  return depths.reduce((sum, depth) => sum + depth, 0) / depths.length;
}

/** Newell's method. The length is twice the area. */
export function normalOf(corners: Vector[]): Vector {
  let [x, y, z] = [0, 0, 0];
  corners.forEach((a, i) => {
    const b = corners[(i + 1) % corners.length]!;
    x += (a[1] - b[1]) * (a[2] + b[2]);
    y += (a[2] - b[2]) * (a[0] + b[0]);
    z += (a[0] - b[0]) * (a[1] + b[1]);
  });
  return [x, y, z];
}

function dot(a: Vector, b: Vector): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}
