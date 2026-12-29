import { cowBody, cowHead, hedgehogBall, hedgehogBody, hedgehogHead, moleBody, molePaws, sheepBody, sheepEar, sheepHead, snail, swallow } from "./animals.ts";
import { ball, drawForms, limb, lump, mirrored } from "./forms.ts";
import type { Form, Joint, View } from "./forms.ts";
import type { Variant } from "./model.ts";
import { airfoil, drawModel, fillOf, normalOf, solidOf } from "./solid.ts";
import type { Camera, Vector } from "./solid.ts";

/** What happens after a crash. Nobody gets hurt. */
export const CRASHES = ["stuck", "kit", "mole", "stars", "cow", "parachute", "glue", "cloud", "hedgehog", "snail", "windsock", "tape", "sheep", "paperPlane"] as const;

export type Crash = (typeof CRASHES)[number];

/** The scenes are drawn for a model of this length. */
export const GLIDER_LENGTH_PX = 92;

/** From the other quarter than in flight, so that no wing reaches deep into the ground. */
const CAMERA: Camera = { turn: Math.PI / 2 + 0.3, tilt: 0.22, isPerspective: false };

/** The model for a `CrashScene`. */
export function wreckOf(variant: Variant): string {
  const solid = solidOf(variant);
  const pxPerMm = GLIDER_LENGTH_PX / (solid.endMm - solid.noseMm);
  return drawModel(solid, CAMERA, { x: solid.noseMm * pxPerMm * Math.sin(CAMERA.turn), y: 0, pxPerMm });
}

/**
 * Chooses the next one. All come once before the first repeats, and never the same twice in a row.
 * `seen` lists the earlier ones, the last one at the end. `random` gives a number from 0 to below 1.
 */
export function nextCrash(seen: readonly Crash[], random: () => number): Crash {
  const inRound = seen.slice(seen.length - (seen.length % CRASHES.length));
  const left = CRASHES.filter((crash) => !inRound.includes(crash) && crash !== seen.at(-1));
  return left[Math.floor(random() * left.length)]!;
}

export interface CrashScene {
  /** The model as SVG. Its nose is at the origin and points to the right. */
  glider: string;
  /** Where there is room for the others: 1 on the right, -1 on the left. */
  side: 1 | -1;
  labels: { kit: string; glue: string };
  /** Where the flight began. */
  startX: number;
  /** How far it went, with its unit. */
  distance: string;
}

/** SVG around the point of impact, as large as the model beside it. `crashes.css` moves it and ends in a still picture. */
export function crashScene(crash: Crash, scene: CrashScene): string {
  const clip = '<clipPath id="above-ground"><rect x="-3000" y="-600" width="6000" height="604"/></clipPath>';
  return `${clip}<g class="crash" clip-path="url(#above-ground)">${SCENES[crash](scene)}</g>`;
}

const SCENES: Record<Crash, (scene: CrashScene) => string> = {
  stuck: ({ glider }) => `${stuckGlider(glider, "sway")}
    <g transform="translate(-27 -84) rotate(-14) scale(0.78)"><g class="flutter-in">${BUTTERFLY}</g></g>`,

  kit: ({ glider, side, labels }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 104)} 0)"><g class="appear">${partsSheet(labels.kit)}</g></g>`,

  mole: ({ glider, side }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 72)} 0)">
      ${shadow(36)}
      <g class="rise">${facing(side, moleBody(), MOLE_VIEW)}</g>
      ${facing(side, [heap(33, 12, 4)])}
      <g class="paws">${facing(side, molePaws(), MOLE_VIEW)}</g>
    </g>`,

  stars: ({ glider }) => `${stuckGlider(glider)}
    <g transform="translate(-34 -92) scale(1 0.3)">${[0, 1, 2].map((i) => orbitingStar(i)).join("")}</g>
    <g transform="translate(24 -78)"><g class="glide-in">${swallow(-0.5, 0.75)}</g></g>
    <g transform="translate(52 -104) scale(0.8)"><g class="glide-in later">${swallow(-0.2, 0.55)}</g></g>`,

  cow: ({ glider, side }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 88)} -1)"><g class="appear">
      ${shadow(34)}
      ${facing(side, cowBody(), COW_VIEW)}
      <g transform="translate(${-27 * side} -45)"><g class="${side === 1 ? "look-up" : "look-up mirrored"}">
        <g transform="translate(${27 * side} 45)">${facing(side, cowHead(), COW_VIEW)}</g>
      </g></g>
      ${grass(-25 * side)}${grass(22 * side)}
    </g></g>`,

  parachute: ({ glider, side }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 70)} 0)">
      <g class="touch-down">${shadow(9)}</g>
      <g class="float"><g transform="translate(0 -88)"><g class="swing"><g transform="translate(0 88)">${parachute()}</g></g></g></g>
    </g>`,

  glue: ({ glider, side, labels }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 56)} 0)"><g class="${side === 1 ? "slide-in" : "slide-in mirrored"}">
      ${shadow(14)}
      <g class="${side === 1 ? "lean" : "lean mirrored"}">${drawForms(glueTube())}<text class="label" y="-34" text-anchor="middle">${labels.glue}</text></g>
    </g></g>`,

  cloud: ({ glider }) => `${stuckGlider(glider)}
    <g transform="translate(-22 -122)"><g class="drift">
      <g class="rain">${RAIN}</g>
      ${drawForms([cloudForm()], { tilt: 0.05, isFolded: true })}
    </g></g>`,

  hedgehog: ({ glider, side }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 60)} 0)">
      <g class="${side === 1 ? "walk-in" : "walk-in mirrored"}"><g class="walker">
        ${shadow(17)}
        ${facing(side, hedgehogBody(), HEDGEHOG_VIEW)}
        <g transform="translate(${-9 * side} -9)"><g class="${side === 1 ? "sniff" : "sniff mirrored"}"><g transform="translate(${9 * side} 9)">${facing(side, hedgehogHead(), HEDGEHOG_VIEW)}</g></g></g>
      </g></g>
      <g class="rolled">${shadow(12)}${facing(side, hedgehogBall())}</g>
    </g>`,

  snail: ({ glider }) => `${stuckGlider(glider)}
    <path class="trail" pathLength="1" d="M-15.8 -34.5L-24.6 -54.5"/>
    <g transform="translate(-25.8 -57.2)"><g class="crawl">${snail(1.15)}</g></g>`,

  windsock: ({ glider, side }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 62)} 0)"><g class="appear">${windsock(side)}</g></g>`,

  tape: ({ glider, startX, distance }) => `${measuredFlight(startX, distance)}${stuckGlider(glider)}`,

  sheep: ({ glider, side }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 92)} -1)"><g class="appear">
      ${shadow(24)}
      ${facing(side, sheepBody(), SHEEP_VIEW)}
      <g transform="translate(${-13 * side} -19)"><g class="${side === 1 ? "graze" : "graze mirrored"}"><g transform="translate(${13 * side} 19)">
        ${facing(side, sheepHead(), SHEEP_VIEW)}
        <g transform="translate(${-16 * side} -15)"><g class="${side === 1 ? "listen" : "listen mirrored"}"><g transform="translate(${16 * side} 15)">${facing(side, sheepEar(), SHEEP_VIEW)}</g></g></g>
      </g></g></g>
      ${grass(-26 * side)}${grass(-18 * side)}${grass(15 * side)}
    </g></g>`,

  paperPlane: ({ glider, side }) => `${stuckGlider(glider)}
    <g transform="translate(${beside(side, 76)} 0)">
      <g class="touch-down">${shadow(17)}</g>
      <g class="${side === 1 ? "land" : "land mirrored"}">${facing(side, paperPlane(), { turn: -0.5, tilt: 0.34 })}</g>
    </g>`,
};

const MOLE_VIEW: View = { turn: -0.5, tilt: 0.24 };
const HEDGEHOG_VIEW: View = { turn: -0.3 };
const SHEEP_VIEW: View = { turn: -0.38 };

const COW_VIEW: View = { turn: -0.42, tilt: 0.12 };

/** The tail of the model points to the left, so the others need more room there. */
function beside(side: 1 | -1, distance: number): number {
  return side === 1 ? distance : -(distance + 40);
}

/** The forms look to the left. The light stays where it is when they look to the right. */
function facing(side: 1 | -1, forms: Form[], { turn = 0, ...view }: View = {}): string {
  return drawForms(side === 1 ? forms : forms.map(mirrored), { turn: turn * side, ...view });
}

function shadow(halfWidth: number): string {
  return `<ellipse class="shadow" cx="3" cy="1" rx="${halfWidth}" ry="${2.2 + halfWidth * 0.03}"/>`;
}

function stuckGlider(glider: string, motion = ""): string {
  return `${shadow(26)}<g class="settle"><g transform="translate(0 4) rotate(62)"><g class="${motion}">${glider}</g></g></g>${drawForms([heap(17, 6.5, 1)])}`;
}

/** Loose earth. */
function heap(halfWidth: number, height: number, seed: number): Form {
  const rough = ([x, near, up]: Vector) => 1 + 0.08 * Math.sin(5 * x + seed) * Math.cos(4 * near + 2 * seed) + 0.035 * Math.sin(9 * x + 7 * near + 6 * up + seed);
  return lump([0, 0, 0], rough, [halfWidth, halfWidth * 0.5, height], "earth", 26, 64);
}

function grass(x: number): string {
  const blades = [[-4, -3, 7], [-1.5, -1, 10], [1, 1.5, 8], [3.5, 4, 6]] as const;
  const blade = ([at, lean, high]: readonly [number, number, number]) => `M${at - 0.7} 2Q${at} ${-high / 2} ${at + lean} ${-high}Q${at + 0.9} ${-high / 2} ${at + 0.7} 2Z`;
  return `<path class="grass" d="${blades.map((b) => blade([b[0] + x, b[1], b[2]])).join("")}"/>`;
}

function parachute(): string {
  const gores = 12;
  const [radius, high, rim] = [33, 25, 63];
  const at = (angle: number, share: number, scale = 1): Vector => {
    const billow = 1 + 0.05 * Math.abs(Math.sin((gores * angle) / 2)) * share;
    const slope = share * 1.72;
    const r = radius * Math.sin(slope) * billow * scale;
    return [r * Math.cos(angle), r * Math.sin(angle), rim + high * Math.cos(slope) + 3 * share ** 6 * Math.abs(Math.sin((gores * angle) / 2))];
  };
  const [around, rings] = [gores * 10, 18];
  const cloth = Array.from({ length: around * rings }, (_, i) => {
    const [step, ring] = [i % around, Math.floor(i / around)];
    const [a, b] = [(2 * Math.PI * step) / around, (2 * Math.PI * (step + 1)) / around];
    const [inner, outer] = [Math.max(0.001, ring / rings), (ring + 1) / rings];
    return { corners: [at(a, inner), at(a, outer), at(b, outer), at(b, inner)], tone: Math.floor(step / 10) % 2 === 0 ? "model" : "sail" };
  });
  const lining = cloth.map(({ corners }) => ({ corners: [...corners].reverse(), tone: "lining" }));
  const tilt = -0.2;
  const seen = ([x, near, up]: Vector) => `${(x).toFixed(1)} ${(near * Math.sin(tilt) - up * Math.cos(tilt)).toFixed(1)}`;
  const line = (gore: number) => {
    const angle = (2 * Math.PI * gore) / gores;
    return `M${seen(at(angle, 1))}L${Math.cos(angle) < 0 ? -3.6 : 3.6} -27`;
  };
  const lines = (isNear: boolean) =>
    `<path class="cord" d="${Array.from({ length: gores }, (_, i) => i).filter((i) => Math.sin((2 * Math.PI * i) / gores) > 0.1 === isNear).map(line).join("")}"/>`;
  return `${drawForms([lining], { tilt })}${lines(false)}${drawForms(jumper())}${lines(true)}${drawForms([cloth], { tilt })}`;
}

function jumper(): Form[] {
  const boot = ([, , up]: Vector) => (up < 3 ? "fur" : "overall");
  const both = (joints: [number, number, number, number, number][], tone: string | ((p: Vector) => string)) =>
    [-1, 1].map((side) => limb(joints.map(([x, ...rest]) => [x * side, ...rest] as const), tone, { rings: 4 }));
  return [
    limb([[0, 0, 9.5, 2.4, 3], [0, 0, 13, 2.6, 3.2], [0, 0, 18, 2.8, 3.9], [0, 0, 20.4, 1.6, 2.2], [0, 0, 21.6, 1.2, 1.2]], "overall"),
    ...both([[1.7, 0, 11, 1.8, 1.8], [2.4, 1.6, 6.4, 1.5, 1.5], [2.4, 0.4, 2, 1.2, 1.2], [2.5, 1.2, 0, 1.6, 1.4]], boot),
    ...both([[3.4, 0, 19, 1.4, 1.4], [5.8, 0.6, 21, 1.1, 1.1], [4.2, 0.8, 26.5, 0.9, 0.9]], "overall"),
    ball([0, 0, 24.2], [2.9, 3, 3.3], ([, near, up]) => (up > 24 || near < 0.6 ? "signal" : "skin")),
  ];
}

function glueTube(): Form[] {
  const label = ([, , up]: Vector) => (up > 27.5 && up < 42 ? "fur" : "model");
  return [
    limb([[0, 0, 0, 7, 7], [0, 0, 0.6, 7.3, 7.3], [0, 0, 8.6, 6.4, 6.4], [0, 0, 9.4, 5.8, 5.8]], "signal", { rings: 4 }),
    limb([[0, 0, 9, 4, 4], [0, 0, 11, 4.2, 4.2], [0, 0, 14.5, 10, 10], [0, 0, 16.5, 10.8, 10.8], [0, 0, 30, 10.2, 11.2], [0, 0, 44, 7.6, 12.2], [0, 0, 56, 3.6, 13.2], [0, 0, 62, 1.2, 13.6]], label, { rings: 14 }),
    limb([[-13.8, 0.4, 63, 1.5, 2.2], [13.8, 0.4, 63, 1.5, 2.2]], "sail", { rings: 2 }),
  ];
}

function cloudForm(): Form {
  const puffs: [Vector, number][] = [[[-19, 0, -1], 11], [[-8, 3, 6], 14], [[6, 0, 8], 13], [[17, 3, 1], 12], [[28, 0, -3], 8], [[-29, 0, -4], 7], [[2, 6, -2], 14]];
  const surface = (direction: Vector) => {
    const flat: Vector = [direction[0] * 2, direction[1], direction[2]];
    const far = puffs.map(([center, radius]) => {
      const along = dot(flat, center) / dot(flat, flat);
      const miss = dot(center, center) / dot(flat, flat) - along ** 2;
      const reach = radius ** 2 / dot(flat, flat) - miss;
      return reach < 0 ? 0 : along + Math.sqrt(reach);
    });
    const most = Math.max(...far, 6);
    return direction[2] < 0 ? Math.min(most, 9 / -direction[2]) : most;
  };
  return lump([0, 0, 0], surface, [2, 1, 1], "cloud", 30, 56);
}

/** The wind is gone. Each part hangs on the one before it. */
function windsock(side: 1 | -1): string {
  const high = 74;
  const stripes = ["signal", "model", "sail", "model", "sail"];
  const droop = [8, 46, 68, 79, 84, 86].map((degrees) => (degrees * Math.PI) / 180);
  let [x, up, radius] = [1.6, high - 6.4, 6];
  let [inside, ends] = ["", ""];
  for (const [i, tone] of stripes.entries()) {
    const [from, to] = [droop[i]!, droop[i + 1]!];
    const [joints, steps]: [Joint[], number] = [[[x, 0, up, radius, radius]], 6];
    const pivot = `${x * side} ${-up}`;
    const back = `${-x * side} ${up}`;
    for (let step = 0; step < steps; step++) {
      const angle = from + ((to - from) * (step + 0.5)) / steps;
      [x, up, radius] = [x + Math.cos(angle) * 1.6, up - Math.sin(angle) * 1.6, radius - 0.12];
      joints.push([x, 0, up, radius, radius]);
    }
    inside += `<g transform="translate(${pivot})"><g class="hang hang-${i}${side === 1 ? "" : " mirrored"}"><g transform="translate(${back})">${facing(side, [limb(joints, tone, { rings: 1 })])}`;
    ends += "</g></g></g>";
  }
  const pole = [limb([[0, 0, 0, 1.1, 1.1], [0, 0, high, 0.8, 0.8]], "sail"), ball([0, 0, high + 1], [1.7, 1.7, 1.7])];
  return `${shadow(8)}${drawForms(pole)}${inside}${ends}`;
}

/** A dimension line as on the plan. The tape comes out of its case at the start. */
function measuredFlight(startX: number, distance: string): string {
  const peg = (x: number) => limb([[x, 0, 0, 1, 1], [x, 0, 15, 1.3, 1.3], [x, 0, 16, 1.3, 1.3]], "sail", { rings: 2 });
  const tape = [limb([[-9, -2.4, 7, 6.6, 6.6], [-9, -2, 7, 7, 7], [-9, 2, 7, 7, 7], [-9, 2.4, 7, 6.6, 6.6]], "sail", { rings: 2, reference: [1, 0, 0] }), limb([[-9, 2.4, 7, 3, 3], [-9, 3.2, 7, 2.6, 2.6]], "signal", { rings: 2, reference: [1, 0, 0] })];
  const isShort = Math.abs(startX) < 90;
  const label = isShort ? `x="${startX - 20}" text-anchor="end"` : `x="${startX / 2 - 12}" text-anchor="middle"`;
  return `<g transform="translate(${startX} 0)"><g class="appear">${shadow(14)}${drawForms([...tape, peg(0)])}</g></g>
    <path class="measure" pathLength="1" d="M${startX} -12H0"/>
    <g class="measured"><path class="dimension" d="M0 -18V0"/><text class="distance" ${label} y="-17">${distance}</text></g>`;
}

/** Folded from one sheet. Each part is seen from both sides. */
function paperPlane(): Form[] {
  const nose: Vector = [-21, 0, 4.6];
  const [keelFront, keelBack]: Vector[] = [[-17, 0, 2.4], [15, 0, 0]];
  const foldAt = (side: number): Vector => [15, side * 1.6, 7.4];
  const sheet = (corners: Vector[], tone: string): Form => [{ corners, tone }, { corners: [...corners].reverse(), tone }];
  return [-1, 1].flatMap((side) => [
    sheet([nose, keelFront!, keelBack!, foldAt(side)], "sail"),
    sheet([nose, foldAt(side), [15, side * 14, 9.6]], "model"),
  ]);
}

/** The counter-rotation keeps the star upright on its flat circle. */
function orbitingStar(index: number): string {
  const degrees = index * 120 + 20;
  return `<g transform="rotate(${degrees})"><g class="orbit"><g transform="translate(40 0)"><g class="upright"><g transform="rotate(${-degrees}) scale(1 3.33)">${star()}</g></g></g></g></g>`;
}

/** Each point has a lit and a shaded half. */
function star(): string {
  const corner = (i: number): Vector => {
    const angle = (Math.PI * i) / 5;
    const radius = i % 2 === 0 ? 6 : 2.5;
    return [Math.sin(angle) * radius, -Math.cos(angle) * radius, 0];
  };
  const middle: Vector = [0, 0, 2.6];
  const flat = ([x, y]: Vector) => `${x.toFixed(2)} ${y.toFixed(2)}`;
  const facets = Array.from({ length: 10 }, (_, i) => [middle, corner(i), corner(i + 1)]);
  const outline = `<path class="edge" d="M${Array.from({ length: 10 }, (_, i) => flat(corner(i))).join("L")}Z"/>`;
  return outline + facets.map((facet) => `<path fill="${fillOf("model", normalOf(facet))}" d="M${facet.map(flat).join("L")}Z"/>`).join("");
}

const RAIN = [[-26, 4], [-17, 13], [-8, 2], [0, 15], [9, 5], [17, 12], [25, 3]]
  .map(([x, y], i) => `<g transform="translate(${x} ${y! + 14})"><path class="drop drop-${i % 3}" d="M0 0L-2.4 9"/></g>`)
  .join("");

const BUTTERFLY = `<g class="wings">${[-1, 1]
  .map(
    (side) => `<g transform="scale(${side} 1)">
      <path class="wing" d="M0 0C5 -3 10 -2.4 10.4 1C10.4 5 6 7.4 3.6 5.4C1.8 4 0.6 2 0 0Z"/>
      <path class="wing" d="M0 -1C1.6 -7 7 -13 12.4 -13.4C14.6 -13 13 -6 9.6 -2.8C6.6 -0.6 2.4 0 0 -1Z"/>
      <path class="tip" d="M8.4 -11.7C10 -12.8 11.4 -13.4 12.4 -13.4C14.6 -13 13 -6 9.6 -2.8C11 -6 11.2 -9.6 8.4 -11.7Z"/>
      <path class="vein" d="M0 -1L8.6 -9.4M0 -1L10 -6.4M0 -1L8.6 -2.8M0 0L8.8 -0.4M0 0L8.4 3.4M0 0L5 5.2"/>
      <ellipse class="spot" cx="6.6" cy="-7.6" rx="1.5" ry="1"/>
    </g>`,
  )
  .join("")}</g><path class="body" d="M0 -4.6C0.9 -4 0.9 -1.6 0.7 0.4C0.6 2.8 0.4 4.4 0 5C-0.4 4.4 -0.6 2.8 -0.7 0.4C-0.9 -1.6 -0.9 -4 0 -4.6Z"/>
  <path class="vein" d="M0 -4.6L-2 -8M0 -4.6L2 -8"/>`;

/** What a kit contains, laid out in order. */
function partsSheet(title: string): string {
  const [width, height] = [148, 98];
  const left = -width / 2;
  const top = -height - 3;
  const profile = (chord: number, thickness: number) => airfoil(thickness, 0.02).map(([x, y]) => `${(x * chord).toFixed(2)} ${(-y * chord).toFixed(2)}`).join("L");
  const rib = (chord: number) => {
    const hole = (at: number, size: number) => `<ellipse class="hole" cx="${chord * at}" cy="${-chord * 0.022}" rx="${chord * size}" ry="${chord * size * 0.72}"/>`;
    return `<path class="wood" d="M${profile(chord, 0.13)}Z"/>${hole(0.17, 0.04)}${hole(0.45, 0.05)}${hole(0.62, 0.035)}<path class="hole" d="M${chord * 0.29} ${-chord * 0.081}h1.3v${chord * 0.03}h-1.3ZM${chord * 0.29} ${chord * 0.02}h1.3v${chord * 0.03}h-1.3Z"/>`;
  };
  const ribs = Array.from({ length: 10 }, (_, i) => {
    const [column, row] = [i % 5, Math.floor(i / 5)];
    return `<g transform="translate(${left + 9 + column * 27} ${top + 24 + row * 10})">${rib(23 - i * 0.95)}</g>`;
  }).join("");
  const half = (up: number) =>
    limb([[-62, 0, up, 0.3, 0.3], [-58, 0, up, 2.2, 2.4], [-47, 0, up, 3.8, 4.3], [-34, 0, up, 3.9, 4.4], [-12, 0, up, 2.2, 2.6], [8, 0, up, 1.3, 1.6], [24, 0, up, 1, 1.2]], ([x, , z]) => (z > up + 0.6 && x > -54 && x < -38 ? "canopy" : "model"), { rings: 7 });
  const spar = (y: number, to: number) => `<path class="wood" d="M${left + 9} ${y}H${to}L${to} ${y + 1.2}L${left + 9} ${y + 2.2}Z"/>`;
  const dimension = (from: number, to: number, y: number) => `<path class="dimension" d="M${from} ${y}H${to}M${from} ${y - 2}v4M${to} ${y - 2}v4"/>`;
  return `${shadow(width / 2)}
    <rect class="board" x="${left}" y="${top}" width="${width}" height="${height + 3}"/>
    <path class="raster" d="${Array.from({ length: 14 }, (_, i) => `M${left + (i + 1) * 10} ${top}V0`).join("")}${Array.from({ length: 10 }, (_, i) => `M${left} ${top + (i + 1) * 9.6}H${-left}`).join("")}"/>
    <text class="title" x="${left + 8}" y="${top + 12}">${title}</text>
    <g class="lay one">${ribs}</g>
    <g class="lay two">${spar(top + 45, 58)}${spar(top + 50, 58)}${dimension(left + 9, 58, top + 56)}</g>
    <g class="lay three">${drawForms([half(32), half(20)], { tilt: 0 })}</g>
    <g class="lay four">
      <path class="wood" d="M36 ${top + 65}L64 ${top + 67}V${top + 73}L36 ${top + 75}Z"/><path class="fold" d="M50 ${top + 66}V${top + 74}M36 ${top + 72}L64 ${top + 71}"/>
      <path class="wood" d="M42 ${top + 93}L49 ${top + 80}H56L58 ${top + 93}Z"/><path class="fold" d="M53 ${top + 80}V${top + 93}"/>
      ${dimension(-62, 24, top + 91)}
    </g>`;
}

function dot(a: Vector, b: Vector): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}
