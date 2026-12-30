import { crashScene, GLIDER_LENGTH_PX, nextCrash, wreckOf } from "../../desktop/ui/crashes.ts";
import type { Crash } from "../../desktop/ui/crashes.ts";
import { formatFor, onShow, tellApp } from "./page.ts";
import type { Results } from "./page.ts";

/** Where the app drew the end of the flight, in points of the page. */
interface Landing {
  /** A new number brings another scene. */
  flight: number;
  x: number;
  groundY: number;
  /** Where the flight began. */
  startX: number;
  distanceM: number;
  gliderLength: number;
}

/** What a scene needs beside and above the model at its full size. */
const REACH_PX = { left: 218, right: 178, up: 150 };
/** What the crashed model needs to each side. */
const WRECK_REACH_PX = 60;

const drawing = document.querySelector<SVGSVGElement>("#flight")!;
const seen: Crash[] = [];
let shownFlight: number | undefined;

/** An empty subject removes the scene. */
onShow((options, t, json) => {
  if (options.subject === "") {
    drawing.replaceChildren();
    return;
  }
  const landing: Landing = JSON.parse(options.subject);
  if (landing.flight !== shownFlight) seen.push(nextCrash(seen, Math.random));
  shownFlight = landing.flight;
  const { variants, shown }: Results = JSON.parse(json);
  const { innerWidth: width } = window;
  const side = landing.x > width / 2 ? -1 : 1;
  const room = side === 1 ? (width - landing.x) / REACH_PX.right : landing.x / REACH_PX.left;
  const flownScale = landing.gliderLength / GLIDER_LENGTH_PX;
  // On a phone, the flying model is small. The scene comes closer, as far as there is room.
  const scale = Math.max(flownScale, Math.min(1, room, landing.groundY / REACH_PX.up));
  const reach = WRECK_REACH_PX * scale;
  const x = Math.max(reach, Math.min(width - reach, landing.x));
  const scene = crashScene(seen.at(-1)!, {
    glider: wreckOf(variants[shown]!.variant),
    side,
    labels: t.testFlight.crash,
    startX: (landing.startX - x) / scale,
    distance: `${formatFor(options.locale)(landing.distanceM, 1, 1)} m`,
  });
  drawing.innerHTML = `<g transform="translate(${x} ${landing.groundY}) scale(${scale})"><g class="closer" style="--flown: ${flownScale / scale}">${scene}</g></g>`;
  tellApp("crash");
});
