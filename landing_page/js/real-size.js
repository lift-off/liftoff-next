/** Plays the clip while it is on screen. Without this script the browser shows its own controls. */
const clip = document.querySelector("#real-size video");
const toggle = document.querySelector("#real-size .clip-toggle");

let isWanted = !matchMedia("(prefers-reduced-motion: reduce)").matches;
let isVisible = false;

function update() {
  toggle.setAttribute("aria-pressed", String(!isWanted));
  if (isWanted && isVisible) clip.play().catch(() => {});
  else clip.pause();
}

clip.controls = false;
toggle.hidden = false;
toggle.addEventListener("click", () => {
  isWanted = !isWanted;
  update();
});
new IntersectionObserver(
  ([entry]) => {
    isVisible = entry.isIntersecting;
    update();
  },
  { threshold: 0.4 },
).observe(clip);
update();
