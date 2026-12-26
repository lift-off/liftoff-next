/** A line chart as SVG text. The x axis is shared between charts, so its range comes from outside. */
export interface LineChart {
  points: { x: number; y: number; isUncertain: boolean }[];
  xRange: readonly [number, number];
  /** The point with the marker. */
  selected: number;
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
  const marker = points[selected];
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
