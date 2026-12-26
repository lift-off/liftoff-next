/** A line chart as SVG text. The x axis is shared between charts, so its range comes from outside. */
export interface LineChart {
  points: { x: number; y: number; isUncertain: boolean }[];
  xRange: readonly [number, number];
  /** The point with the marker. */
  selected: number | undefined;
  label: string;
  format(value: number): string;
}

const SIZE = { width: 370, height: 132 };
const PLOT = { left: 34, right: 360, top: 8, bottom: 112 };

export function lineChart({ points, xRange, selected, label, format }: LineChart): string {
  const yTicks = ticks(0, Math.max(...points.map((p) => p.y)), 3);
  const xTicks = ticks(...xRange, 5);
  const x = (value: number) => chartX(value, xRange);
  const y = (value: number) => round(PLOT.bottom - (value / yTicks.at(-1)!) * (PLOT.bottom - PLOT.top));
  const grid = yTicks.map((tick) => `M${PLOT.left} ${y(tick)}H${PLOT.right}`).join("");
  const yLabels = yTicks.map((tick) => `<text x="${PLOT.left - 6}" y="${y(tick) + 4}" text-anchor="end">${format(tick)}</text>`);
  const xLabels = xTicks
    .filter((tick) => tick >= xRange[0] && tick <= xRange[1])
    .map((tick) => `<text x="${x(tick)}" y="${PLOT.bottom + 15}" text-anchor="middle">${format(tick)}</text>`);

  let certain = "";
  let uncertain = "";
  points.slice(1).forEach((to, i) => {
    const from = points[i]!;
    const line = `M${x(from.x)} ${y(from.y)}L${x(to.x)} ${y(to.y)}`;
    if (from.isUncertain || to.isUncertain) uncertain += line;
    else certain += line;
  });
  const marker = selected === undefined ? undefined : points[selected];
  const isRight = marker && x(marker.x) > SIZE.width * 0.6;
  return `<svg viewBox="0 0 ${SIZE.width} ${SIZE.height}">
    <path class="chart-grid" d="${grid}"/>${yLabels.join("")}${xLabels.join("")}
    <path class="chart-line uncertain" d="${uncertain}"/><path class="chart-line" d="${certain}"/>
    ${
      marker
        ? `<path class="chart-cursor" d="M${x(marker.x)} ${PLOT.top}V${PLOT.bottom}"/>
    <circle class="chart-marker" cx="${x(marker.x)}" cy="${y(marker.y)}" r="5"/>
    <text class="chart-value" x="${x(marker.x) + (isRight ? -8 : 8)}" y="${PLOT.bottom - 7}" text-anchor="${isRight ? "end" : "start"}">${label}</text>`
        : ""
    }
  </svg>`;
}

/** The index of the point closest to a horizontal place in the chart, given as share of its width. */
export function nearestPoint(xs: number[], xRange: readonly [number, number], share: number): number {
  const at = share * SIZE.width;
  let best = 0;
  xs.forEach((value, i) => {
    if (Math.abs(chartX(value, xRange) - at) < Math.abs(chartX(xs[best]!, xRange) - at)) best = i;
  });
  return best;
}

/** Round numbers that enclose the range. */
export function ticks(min: number, max: number, count: number): number[] {
  const rough = (max - min) / count || 1;
  const power = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((f) => f * power).find((s) => s >= rough) ?? rough;
  const first = Math.floor(min / step);
  const last = Math.max(first + 1, Math.ceil(max / step - 1e-9));
  return Array.from({ length: last - first + 1 }, (_, i) => Number(((first + i) * step).toFixed(6)));
}

function chartX(value: number, [min, max]: readonly [number, number]): number {
  return round(PLOT.left + ((value - min) / (max - min || 1)) * (PLOT.right - PLOT.left));
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}

type PolarPoints = [liftCoefficient: number, dragCoefficient: number][];

export interface PolarChart {
  selected: PolarPoints;
  others: PolarPoints[];
  compared: PolarPoints | undefined;
  /** The index of a point of the selected polar. */
  hovered?: number | undefined;
  label?: string | undefined;
  axes: { lift: string; drag: string };
  format(value: number, decimals?: number, minDecimals?: number): string;
}

const POLAR_SIZE = { width: 520, height: 300 };
const POLAR_PLOT = { left: 40, right: 508, top: 10, bottom: 272 };
/** Above this drag hardly any model flies on purpose. */
const USUAL_MAX_DRAG = 0.05;

/** Lift over drag as SVG text. The drag axis is the same for all usual airfoils, so that airfoils are easy to compare. */
export function polarChart({ selected, others, compared, hovered, label, axes, format }: PolarChart): string {
  const { left, right, top, bottom } = POLAR_PLOT;
  const { x, y, lifts, maxDrag } = polarScale({ selected, compared });
  const drags = [0, 1, 2, 3, 4, 5].map((n) => (n / 5) * maxDrag);
  const line = (points: PolarPoints, name: string) =>
    `<path class="chart-line ${name}" d="M${points.map(([lift, drag]) => `${x(drag)} ${y(lift)}`).join("L")}"/>`;
  const grid = lifts.map((lift) => `M${left} ${y(lift)}H${right}`).join("") + drags.map((drag) => `M${x(drag)} ${top}V${bottom}`).join("");
  const labels = [
    ...lifts.map((lift) => `<text x="${left - 6}" y="${y(lift) + 4}" text-anchor="end">${format(lift, 1, 1)}</text>`),
    ...drags.map((drag) => `<text x="${x(drag)}" y="${bottom + 15}" text-anchor="middle">${format(drag, 2, 2)}</text>`),
  ];
  labels.push(
    `<text class="axis" x="${left + 6}" y="${top + 13}">${axes.lift}</text>`,
    `<text class="axis" x="${right - 6}" y="${bottom - 7}" text-anchor="end">${axes.drag}</text>`,
  );
  const point = hovered === undefined ? undefined : selected[hovered];
  const isRight = point !== undefined && x(point[1]) > POLAR_SIZE.width * 0.6;
  const marker = point
    ? `<circle class="chart-marker" cx="${x(point[1])}" cy="${y(point[0])}" r="5"/>
    <text class="chart-value" x="${x(point[1]) + (isRight ? -10 : 10)}" y="${y(point[0]) - 8}" text-anchor="${isRight ? "end" : "start"}">${label}</text>`
    : "";
  return `<svg viewBox="0 0 ${POLAR_SIZE.width} ${POLAR_SIZE.height}" role="img">
    <clipPath id="polar-plot"><path d="M${left} ${top}H${right}V${bottom}H${left}Z"/></clipPath>
    <path class="chart-grid" d="${grid}"/>${labels.join("")}
    <g clip-path="url(#polar-plot)">${others.map((points) => line(points, "other")).join("")}${compared ? line(compared, "compared") : ""}${line(selected, "")}</g>
    ${marker}
  </svg>`;
}

/** The index of the selected polar's point closest to a place in the chart, given as shares of its size. */
export function nearestPolarPoint(chart: Pick<PolarChart, "selected" | "compared">, shareX: number, shareY: number): number {
  const { x, y, maxDrag } = polarScale(chart);
  const distance = ([lift, drag]: PolarPoints[number]) =>
    Math.hypot(x(drag) - shareX * POLAR_SIZE.width, y(lift) - shareY * POLAR_SIZE.height);
  const visible = chart.selected.map((point, i) => ({ i, distance: point[1] > maxDrag ? Infinity : distance(point) }));
  return visible.reduce((best, point) => (point.distance < best.distance ? point : best)).i;
}

function polarScale({ selected, compared }: Pick<PolarChart, "selected" | "compared">) {
  const { left, right, top, bottom } = POLAR_PLOT;
  const leastDrag = Math.min(...selected.map(([, drag]) => drag));
  let maxDrag = USUAL_MAX_DRAG;
  while (leastDrag > 0.7 * maxDrag) maxDrag *= 2;
  const values = [...selected, ...(compared ?? [])].filter(([, drag]) => drag <= maxDrag).map(([lift]) => lift);
  const lifts = ticks(Math.min(-0.2, ...values), Math.max(1.2, ...values), 6);
  const [min, max] = [lifts[0]!, lifts.at(-1)!];
  return {
    lifts,
    maxDrag,
    x: (drag: number) => round(left + (drag / maxDrag) * (right - left)),
    y: (lift: number) => round(bottom - ((lift - min) / (max - min)) * (bottom - top)),
  };
}
