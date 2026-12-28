/** What happens after a crash. Nobody gets hurt. */
export const CRASHES = ["stuck", "kit", "mole", "stars", "cow", "parachute", "glue", "cloud"] as const;

export type Crash = (typeof CRASHES)[number];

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
}

/** SVG around the point of impact, about 130 px to each side and 150 px up. `crashes.css` moves it. */
export function crashScene(crash: Crash, scene: CrashScene): string {
  const clip = '<clipPath id="above-ground"><rect x="-400" y="-600" width="800" height="603"/></clipPath>';
  return `${clip}<g class="crash" clip-path="url(#above-ground)">${SCENES[crash](scene)}</g>`;
}

const SCENES: Record<Crash, (scene: CrashScene) => string> = {
  stuck: (scene) => stuckGlider(scene, "wobble") + CRUMBS,
  kit: ({ labels, side }) => `
    ${CRUMBS}
    <g class="drop first"><path class="solid" d="M-58 -5Q-56 -12 -38 -13L44 -8L62 -7V-3L-40 0Q-56 0 -58 -5Z"/></g>
    <g class="drop second"><path class="fill" d="M-52 -14L48 -14L40 -21L-44 -23Z"/><path class="thin" d="M-48 -17H44"/></g>
    <g class="drop third"><path class="fill" d="M-46 -24L46 -23L38 -30L-40 -32Z"/><path class="thin" d="M-42 -27H42"/></g>
    <g class="drop fourth"><path class="solid" d="M-20 -33H22L17 -39H-15Z"/><path class="solid" d="M-3 -39L4 -56H14L11 -39Z"/></g>
    <g transform="translate(${side * 92} 0)"><g class="sign">
      <path class="line" d="M0 0V-34"/><rect class="solid" x="-31" y="-54" width="62" height="22" rx="3"/>
      <text y="-39" text-anchor="middle">${labels.kit}</text>
    </g></g>`,
  mole: (scene) => `${stuckGlider(scene)}
    <g transform="translate(${scene.side * 74} 0) scale(${scene.side} 1)">
      <g class="rise"><g class="look">
        <path class="fill" d="M-17 6V-20Q-17 -40 0 -40Q17 -40 17 -20V6Z"/>
        <circle class="line-fill" cx="-7" cy="-27" r="5.5"/><circle class="line-fill" cx="7" cy="-27" r="5.5"/><path class="line" d="M-1.5 -27H1.5"/>
        <circle class="ink" cx="-8" cy="-27" r="1.8"/><circle class="ink" cx="6" cy="-27" r="1.8"/>
        <circle class="accent" cx="-1" cy="-19" r="3.4"/>
        <path class="line" d="M-4 -19L-13 -17M-4 -17L-12 -13M3 -19L12 -17M3 -17L11 -13"/>
        <path class="solid" d="M-19 -9q-7 -3 -6 4q5 5 9 1ZM19 -9q7 -3 6 4q-5 5 -9 1Z"/>
      </g></g>
      <path class="earth" d="M-36 3Q-30 -9 -18 -8Q-8 -14 2 -9Q14 -13 22 -7Q32 -7 36 3Z"/>
      <path class="thin" d="M-22 -2h4M-6 -5h5M12 -3h5"/>
    </g>`,
  stars: (scene) => `${stuckGlider(scene)}
    <g transform="translate(-10 -46) scale(1 0.34)">
      ${[0, 1, 2, 3, 4, 5].map((i) => orbiting(i, i % 2 === 0 ? STAR : BIRD)).join("")}
    </g>`,
  cow: (scene) => `${stuckGlider(scene)}
    <g transform="translate(${scene.side * 92} 0) scale(${-scene.side} 1)">
      <path class="solid" d="M-24 -40Q-34 -38 -32 -20V0H-25V-17H12V0H19V-22Q24 -40 10 -41Z"/>
      <path class="ink" d="M-20 -40Q-10 -26 -4 -40ZM2 -30q8 -5 11 2q-3 8 -10 5Z"/>
      <path class="accent" d="M-14 -17q6 8 12 0Z"/>
      <path class="line tail" d="M-31 -34q-8 8 -4 18"/>
      <g transform="translate(15 -37)"><g class="head">
        <path class="solid" d="M-6 -4L4 -13Q16 -15 19 -6L24 6Q22 13 12 11L2 6Z"/>
        <path class="solid" d="M1 -12q-9 -2 -10 4q6 3 11 0ZM14 -13q5 -7 9 -3q-1 5 -7 6Z"/>
        <circle class="ink" cx="11" cy="-5" r="1.9"/>
        <g class="chew"><path class="fill" d="M12 3Q24 0 26 7Q24 14 13 12Z"/><circle class="ink" cx="22" cy="6" r="1.1"/><path class="line" d="M17 11l9 4M18 11l6 8"/></g>
      </g></g>
      <path class="grass" d="M30 0l-3 -8M34 0v-10M38 0l3 -8M-44 0l-3 -7M-40 0l2 -8"/>
    </g>`,
  parachute: (scene) => `${stuckGlider(scene)}
    <g transform="translate(${scene.side * 78} 0)"><g class="float"><g class="swing">
      <g class="canopy"><path class="fill" d="M-36 -74Q-34 -108 0 -108Q34 -108 36 -74Q24 -81 12 -74Q0 -81 -12 -74Q-24 -81 -36 -74Z"/>
      <path class="thin" d="M-12 -74Q-13 -96 0 -108Q13 -96 12 -74M-36 -74L-3 -30M-12 -74L-2 -30M12 -74L2 -30M36 -74L3 -30"/></g>
      <circle class="solid" cx="0" cy="-27" r="7.5"/><path class="accent" d="M-7.5 -28Q-7 -36 0 -36Q7 -36 7.5 -28Z"/>
      <circle class="line-fill" cx="-3" cy="-26" r="2.6"/><circle class="line-fill" cx="3" cy="-26" r="2.6"/>
      <path class="line" d="M0 -19V-9M0 -9L-5 0M0 -9L5 0M0 -16L-8 -11"/><g transform="translate(0 -16)"><path class="line wave" d="M0 0L9 -7"/></g>
    </g></g></g>`,
  glue: (scene) => `${stuckGlider(scene)}
    <g transform="translate(${scene.side * 66} 0)"><g class="walk-${scene.side === 1 ? "left" : "right"}">
      <path class="line leg" d="M-6 -12V0h-5"/><path class="line leg other" d="M6 -12V0h-5"/>
      <g class="bob">
        <path class="fill" d="M-16 -12L-13 -52H13L16 -12Z"/><path class="solid" d="M-18 -12H18V-7H-18Z"/>
        <path class="solid" d="M-6 -52H6V-58H-6Z"/><path class="accent" d="M-4 -58L-2 -68H2L4 -58Z"/>
        <circle class="line-fill" cx="-5" cy="-43" r="3.6"/><circle class="line-fill" cx="5" cy="-43" r="3.6"/><circle class="ink" cx="-5" cy="-42" r="1.4"/><circle class="ink" cx="5" cy="-42" r="1.4"/>
        <path class="line" d="M-4 -36q4 4 8 0"/>
        <text y="-21" text-anchor="middle">${scene.labels.glue}</text>
        <g transform="translate(15 -32)"><path class="line wave" d="M0 0L11 -8"/></g><path class="line" d="M-15 -32L-24 -25"/>
      </g>
    </g></g>`,
  cloud: (scene) => `${stuckGlider(scene)}
    <g transform="translate(${scene.side * 30} -104)"><g class="drift">
      <path class="solid" d="M-34 14Q-48 13 -45 0Q-42 -11 -30 -9Q-26 -25 -8 -23Q4 -31 16 -20Q32 -22 34 -8Q47 -5 43 6Q40 14 30 14Z"/>
      <path class="ink-line" d="M-13 -5q3 -4 6 0M7 -5q3 -4 6 0"/><path class="ink-line" d="M-5 6q5 -5 10 0"/>
      <g transform="translate(22 -14) rotate(32)"><g class="plaster"><rect class="patch" x="-13" y="-4.5" width="26" height="9" rx="4.5"/><path class="thin" d="M-4 -4.5V4.5M4 -4.5V4.5"/></g></g>
      <path class="fill tear" d="M-11 2q-4 6 0 8q4 -2 0 -8Z"/>
    </g></g>`,
};

const STAR = '<path class="accent" d="M0 -8L2.3 -2.6L8 -2.4L3.6 1.3L5 7L0 3.8L-5 7L-3.6 1.3L-8 -2.4L-2.3 -2.6Z"/>';
const BIRD = '<path class="line" d="M-9 -3Q-4 -9 0 -1Q4 -9 9 -3"/><path class="ink" d="M-2 -1h5l3 2l-3 1h-5Z"/>';
const CRUMBS = `<path class="earth" d="M-17 3Q-12 -6 -3 -4Q6 -8 17 3Z"/>${[-24, -13, 14, 26]
  .map((x, i) => `<g transform="translate(${x} 0)"><circle class="ink crumb crumb-${i}" r="${1.4 + (i % 2) * 0.7}"/></g>`)
  .join("")}`;

function stuckGlider({ glider }: CrashScene, className = ""): string {
  return `<g transform="translate(0 5) rotate(64)"><g class="${className}">${glider}</g></g><path class="earth" d="M-17 3Q-12 -6 -3 -4Q6 -8 17 3Z"/>`;
}

/** The counter-rotation keeps the figure upright on its flat circle. */
function orbiting(index: number, figure: string): string {
  const degrees = index * 60;
  return `<g transform="rotate(${degrees})"><g class="orbit"><g transform="translate(48 0)"><g class="upright"><g transform="rotate(${-degrees}) scale(1 2.94)">${figure}</g></g></g></g></g>`;
}
