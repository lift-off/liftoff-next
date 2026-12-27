import { analyzeOutline, readAirfoilFile, saveAirfoil } from "./backend.ts";
import type { Airfoil, FileProblem, Polar } from "./backend.ts";
import { polarChart } from "./charts.ts";
import { ask, element } from "./dom.ts";
import { helpButton } from "./help.ts";
import { PointTable } from "./pointtable.ts";
import type { Point } from "./pointtable.ts";
import { parseNumber } from "./texts.ts";
import type { Texts } from "./texts.ts";

const MARGIN = 2;
/** For the first point of a new polar. */
const USUAL_POINT: Point = [0.1, 0.01];
const LIFT_STEP = 0.1;
/** Decimals of a coordinate that comes from dragging. */
const DRAG_DECIMALS = 4;
/** In CSS pixels. */
const HANDLE_RADIUS = 14;

export interface AirfoilEditorState {
  /** `undefined` changes only the library. */
  documentId: number | undefined;
  /** Empty for a new airfoil without a name. */
  name: string;
  isNew: boolean;
  airfoil: Airfoil;
  t: Texts;
  format(value: number, decimals?: number, minDecimals?: number): string;
}

export interface SavedAirfoil {
  name: string;
  /** The open model has this airfoil and so changed too. */
  isInModel: boolean;
}

/** Lets the user change an airfoil and saves it. `undefined` means canceled. */
export async function editAirfoil(state: AirfoilEditorState): Promise<SavedAirfoil | undefined> {
  const { t, format, isNew } = state;
  const texts = t.airfoilEditor;
  let { airfoil } = state;
  let polarIndex = 0;
  /** The polars belong to this outline. */
  let analyzed = airfoil.coordinates;
  let saved: SavedAirfoil | undefined;

  const button = (textContent: string, action: () => void, title = "") => {
    const node = element("button", { type: "button", textContent, title });
    node.addEventListener("click", action);
    return node;
  };
  const tell = (problem: unknown) => ask(t.fileProblems[problem as FileProblem] ?? String(problem), [t.ok]);

  const name = element("input", { type: "text", value: state.name, autocomplete: "off", spellcheck: false });
  name.disabled = !isNew;
  const description = element("textarea", { value: airfoil.description ?? "", rows: 2 });

  const drawing = element("div", { className: "airfoil-outline editable" });
  const outlineNote = element("p", { className: "note" });
  const polarNote = element("p", { className: "problem" });
  const chart = element("div", { className: "polar-chart" });
  const polarList = element("div", { className: "polar-list" });
  const reynolds = element("input", { type: "text", inputMode: "decimal", autocomplete: "off", ariaLabel: t.terms.reynoldsNumber[0]! });

  const points = () => airfoil.coordinates;
  const coordinates = new PointTable({
    headers: ["x %", "y %"],
    factors: [100, 100],
    between: (before, after) => (before && after ? [(before[0] + after[0]) / 2, (before[1] + after[1]) / 2] : (before ?? after ?? [0, 0])),
    format: (value) => format(value, 4),
    changed(coordinates) {
      airfoil = { ...airfoil, coordinates };
      draw();
    },
    selected: draw,
  });
  const polarPoints = new PointTable({
    headers: [t.liftCoefficientShort, t.terms.dragCoefficient[0]!],
    factors: [1, 1],
    between(before, after) {
      if (before && after) return [(before[0] + after[0]) / 2, (before[1] + after[1]) / 2];
      return before ? [Number((before[0] + LIFT_STEP).toFixed(4)), before[1]] : USUAL_POINT;
    },
    format: (value) => format(value, 5),
    changed: (points) => changePolar({ points }),
    selected: drawPolars,
  });

  function draw(): void {
    drawing.innerHTML = outlineDrawing(points(), coordinates.index);
    drawing.firstElementChild!.ariaLabel = t.outline;
    outlineNote.textContent = texts.pointCount(points().length);
    polarNote.textContent = airfoil.polars!.length > 0 && points() !== analyzed ? texts.oldPolars : "";
  }

  function drawPolars(): void {
    const polars = airfoil.polars!;
    const selected = polars[polarIndex];
    const others = polars.filter((polar) => polar !== selected && polar.points.length > 0).map(({ points }) => points);
    const hasPoints = selected !== undefined && selected.points.length > 0;
    chart.innerHTML = hasPoints
      ? polarChart({ selected: selected.points, others, compared: undefined, hovered: polarPoints.index, label: "", axes: t.polarAxes, format })
      : "";
  }

  /** Values from the user no longer come from a program. */
  function changePolar(changed: Partial<Polar>): void {
    const { method: _, confidence: __, ...polar } = airfoil.polars![polarIndex]!;
    airfoil = { ...airfoil, polars: airfoil.polars!.with(polarIndex, { ...polar, ...changed }) };
    drawPolars();
  }

  function showPolars(polars: Polar[], selected: Polar | undefined): void {
    const sorted = polars.toSorted((a, b) => a.reynolds - b.reynolds);
    airfoil = { ...airfoil, polars: sorted };
    polarIndex = Math.max(0, selected ? sorted.indexOf(selected) : 0);
    const shown = sorted[polarIndex];
    polarList.replaceChildren(
      ...sorted.map((polar) => {
        const node = button(format(polar.reynolds, 0), () => showPolars(sorted, polar));
        node.ariaPressed = String(polar === shown);
        return node;
      }),
    );
    polarList.querySelector('[aria-pressed="true"]')?.scrollIntoView({ block: "nearest" });
    reynolds.value = shown ? format(shown.reynolds, 0) : "";
    polarPoints.show(shown?.points ?? [], 0);
    changeReynolds.disabled = shown === undefined;
    deletePolar.disabled = shown === undefined;
    polarTools.hidden = shown === undefined;
    drawPolars();
    draw();
  }

  /** `undefined` if the number is missing or another polar has it. */
  function enteredReynolds(): number | undefined {
    const value = parseNumber(reynolds.value);
    const isFree = !airfoil.polars!.some((polar) => polar.reynolds === value);
    if (value !== undefined && value > 0 && isFree) return value;
    void ask(texts.reynoldsInvalid, [t.ok]);
    return undefined;
  }
  const changeReynolds = button(texts.change, () => {
    const value = enteredReynolds();
    if (value === undefined) return;
    changePolar({ reynolds: value });
    showPolars(airfoil.polars!, airfoil.polars![polarIndex]);
  }, texts.changeReynoldsHint);
  const deletePolar = button(texts.delete, () => {
    const polars = airfoil.polars!.toSpliced(polarIndex, 1);
    showPolars(polars, polars[Math.min(polarIndex, polars.length - 1)]);
  }, texts.deletePolarHint);
  const addPolar = button(texts.add, () => {
    const value = enteredReynolds();
    if (value === undefined) return;
    const polar: Polar = { reynolds: value, points: [USUAL_POINT] };
    showPolars([...airfoil.polars!, polar], polar);
  }, texts.addPolarHint);

  async function readFile(hasPolars: boolean): Promise<void> {
    try {
      const read = await readAirfoilFile(hasPolars);
      if (!read) return;
      if (read.description && description.value.trim() === "") description.value = read.description;
      if (hasPolars) {
        analyzed = points();
        showPolars(read.polars ?? [], undefined);
      } else {
        airfoil = { ...airfoil, coordinates: read.coordinates };
        coordinates.show(points(), 0);
        draw();
      }
    } catch (error) {
      await tell(error);
    }
  }

  const analyze = button(t.computePolars, () => void computePolars(), texts.computeHint);
  async function computePolars(): Promise<void> {
    analyze.disabled = true;
    const outline = points();
    const polars = await analyzeOutline(outline).catch(() => []);
    analyze.disabled = false;
    if (polars.length === 0) {
      await ask(t.analysisFailed, [t.ok]);
      return;
    }
    analyzed = outline;
    showPolars(polars, undefined);
  }

  // Dragging moves one point. A click only selects it.
  let dragged: number | undefined;
  drawing.addEventListener("pointerdown", (e) => {
    const at = nearestPoint(drawing.firstElementChild as SVGSVGElement, points(), e);
    if (at === undefined) return;
    e.preventDefault();
    (document.activeElement as HTMLElement | null)?.blur();
    dragged = at;
    drawing.setPointerCapture(e.pointerId);
    coordinates.select(at);
  });
  drawing.addEventListener("pointermove", (e) => {
    if (dragged === undefined || (e.movementX === 0 && e.movementY === 0)) return;
    const [x, y] = positionOf(drawing.firstElementChild as SVGSVGElement, e);
    const point: Point = [Number(x.toFixed(DRAG_DECIMALS)), Number(y.toFixed(DRAG_DECIMALS))];
    airfoil = { ...airfoil, coordinates: points().with(dragged, point) };
    coordinates.replace(dragged, point);
    draw();
  });
  for (const type of ["pointerup", "pointercancel"]) drawing.addEventListener(type, () => (dragged = undefined));

  const confirm = element("button", { type: "submit", className: "primary", textContent: t.save });
  const form = element("form");
  const dialog = element("dialog", { className: "airfoil-editor", ariaLabel: isNew ? texts.newTitle : texts.title }, form);
  const field = (label: string, input: HTMLElement) => element("label", {}, label, input);
  const group = (...children: HTMLElement[]) => element("div", { className: "tools" }, ...children);
  const polarTools = group(button(texts.insertRow, () => polarPoints.insert()), button(texts.deleteRow, () => polarPoints.delete()));
  form.append(
    element("header", {}, element("h2", { textContent: isNew ? texts.newTitle : texts.title }), helpButton(t, "airfoils#edit")),
    element("div", { className: "names" }, field(t.modelDetails.name, name), field(t.modelDetails.description, description)),
    drawing,
    element(
      "div",
      { className: "columns" },
      element(
        "section",
        {},
        element("h3", { textContent: texts.outline }),
        outlineNote,
        coordinates.node,
        group(button(texts.insertPoint, () => coordinates.insert()), button(texts.deletePoint, () => coordinates.delete()), button(texts.fromFile, () => void readFile(false), texts.outlineFileHint)),
      ),
      element(
        "section",
        {},
        element("h3", { textContent: texts.polars }),
        polarNote,
        element(
          "div",
          { className: "polar-editor" },
          element("div", {}, polarList, element("label", { className: "reynolds-input" }, "Re", reynolds), group(addPolar, changeReynolds, deletePolar)),
          element("div", {}, polarPoints.node, polarTools),
          chart,
        ),
        group(analyze, button(texts.fromFile, () => void readFile(true), texts.polarFileHint)),
      ),
    ),
    element("div", { className: "buttons" }, button(t.cancel, () => void cancel()), confirm),
  );

  const start = airfoil;
  const isChanged = () => airfoil.coordinates !== start.coordinates || airfoil.polars !== startPolars || description.value !== (start.description ?? "");
  async function cancel(): Promise<void> {
    if (!isChanged() || (await ask(texts.askDiscard, [t.cancel, texts.discard])) === 1) dialog.close();
  }
  dialog.addEventListener("cancel", (e) => {
    e.preventDefault();
    void cancel();
  });
  // Enter ends an input, only the button saves.
  form.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && e.target instanceof HTMLInputElement) e.preventDefault();
  });

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    void save();
  });
  async function save(): Promise<void> {
    const wanted = name.value.trim();
    if (wanted === "") {
      name.focus();
      return;
    }
    confirm.disabled = true;
    const text = description.value.trim();
    const { description: _, ...rest } = airfoil;
    const polars = airfoil.polars!.filter((polar) => polar.points.length > 0);
    try {
      const isInModel = await saveAirfoil(state.documentId, wanted, { ...rest, polars, ...(text === "" ? {} : { description: text }) }, isNew);
      saved = { name: wanted, isInModel };
      dialog.close();
    } catch (error) {
      confirm.disabled = false;
      await (error === "invalid" ? ask(texts.tooFewPoints, [t.ok]) : tell(error));
    }
  }

  document.body.append(dialog);
  dialog.showModal();
  coordinates.show(points(), 0);
  showPolars(airfoil.polars ?? [], undefined);
  const startPolars = airfoil.polars;
  if (isNew) name.select();
  else description.focus();
  await new Promise((resolve) => dialog.addEventListener("close", resolve, { once: true }));
  dialog.remove();
  return saved;
}

function outlineDrawing(points: Point[], selected: number): string {
  const heights = points.map(([, y]) => -y * 100);
  const top = Math.min(-8, ...heights) - MARGIN;
  const height = Math.max(5, ...heights) + MARGIN - top;
  const at = ([x, y]: Point) => `${(x * 100).toFixed(3)} ${(-y * 100).toFixed(3)}`;
  const dots = points.map((point) => `M${at(point)}h0`).join("");
  const marked = points[selected];
  return `<svg viewBox="${-MARGIN} ${top} ${100 + 2 * MARGIN} ${height}" role="img">
    <path class="quarter" d="M${-MARGIN} 0H${100 + MARGIN}"/>
    ${points.length > 0 ? `<path class="surface" d="M${points.map(at).join("L")}"/>` : ""}
    <path class="dots" d="${dots}"/>${marked ? `<path class="dots marked" d="M${at(marked)}h0"/>` : ""}
  </svg>`;
}

/** The pointer as fraction of the chord. */
function positionOf(svg: SVGSVGElement, { clientX, clientY }: PointerEvent): Point {
  const { x, y } = new DOMPoint(clientX, clientY).matrixTransform(svg.getScreenCTM()!.inverse());
  return [x / 100, -y / 100];
}

function nearestPoint(svg: SVGSVGElement, points: Point[], e: PointerEvent): number | undefined {
  const [x, y] = positionOf(svg, e);
  const pixelsPerChord = svg.getScreenCTM()!.a * 100;
  const distances = points.map((point) => Math.hypot(point[0] - x, point[1] - y) * pixelsPerChord);
  const nearest = Math.min(...distances);
  return nearest <= HANDLE_RADIUS ? distances.indexOf(nearest) : undefined;
}
