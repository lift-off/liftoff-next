import { aboutView } from "./aboutview.ts";
import { loadAbout } from "./backend.ts";
import { byId } from "./dom.ts";
import { runSmallWindow } from "./smallwindow.ts";

const render = aboutView(byId("page"), await loadAbout());

await runSmallWindow((_, t) => render(t));
