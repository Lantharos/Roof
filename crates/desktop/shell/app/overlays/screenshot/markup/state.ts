import { batch, createSignal, post, showInk, type AdlerNode, type InkSample, type InkTool } from "@lantharos/adler";

import { locked } from "../../../feeds.ts";
import type { Picture, PointerPicture } from "../feeds.ts";
import { close, serial } from "../state.ts";

export type Tool = "pen" | "highlighter" | "eraser" | "crop";

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Shot {
  picture: Picture;
  pointer: PointerPicture | null;
  output: number;
  placement: Rect;
  origin: [number, number];
  width: number;
  framed: boolean;
}

export const SWATCHES = ["#e62e33", "#ffd60a", "#33bf59", "#3d7afa", "#1a1a1f", "#ffffff"];

const PEN_WIDTH = 4;
const HIGHLIGHTER_WIDTH = 22;
const HIGHLIGHTER_OPACITY = 0.4;
export const ERASER_RADIUS = 10;

type Undo = () => void;

interface Drawn {
  tool: InkTool & object;
  samples: InkSample[];
  shown: boolean;
}

const [shot, setShot] = createSignal<Shot | null>(null);
const [tool, setTool] = createSignal<Tool>("pen");
const [colors, setColors] = createSignal<Record<"pen" | "highlighter", string>>({ pen: SWATCHES[0]!, highlighter: SWATCHES[1]! });
const [crop, setCropSignal] = createSignal<Rect>({ x: 0, y: 0, width: 1, height: 1 });
const [undoable, setUndoable] = createSignal(false);
const history: Undo[] = [];
const strokes = new Map<number, Drawn>();
let canvas: AdlerNode | null = null;

export { colors, crop, setTool, shot, tool, undoable };

export const marking = () => shot() !== null;

export function inkTool(): InkTool {
  const chosen = tool();
  if (chosen === "pen") return { color: colors().pen, width: PEN_WIDTH, pressure: true };
  if (chosen === "highlighter") return { color: colors().highlighter, width: HIGHLIGHTER_WIDTH, opacity: HIGHLIGHTER_OPACITY, beneath: true };
  return chosen === "eraser" ? "eraser" : null;
}

export function color(): string | null {
  const chosen = tool();
  return chosen === "pen" || chosen === "highlighter" ? colors()[chosen] : null;
}

export function paintWith(swatch: string) {
  const chosen = tool();
  if (chosen === "pen" || chosen === "highlighter") setColors({ ...colors(), [chosen]: swatch });
}

function remember(undo: Undo) {
  history.push(undo);
  setUndoable(true);
}

export function undo() {
  history.pop()?.();
  setUndoable(history.length > 0);
}

export function holdCanvas(node: AdlerNode) {
  canvas = node;
}

export function drawn(id: number, samples: InkSample[]) {
  const pen = inkTool();
  if (typeof pen !== "object" || pen === null) return;
  strokes.set(id, { tool: pen, samples, shown: true });
  remember(() => {
    strokes.delete(id);
    if (canvas) showInk(canvas, [id], false);
  });
}

export function erased(ids: number[]) {
  for (const id of ids) strokes.get(id)!.shown = false;
  remember(() => {
    for (const id of ids) strokes.get(id)!.shown = true;
    if (canvas) showInk(canvas, ids, true);
  });
}

export function setCrop(next: Rect, before: Rect) {
  setCropSignal(next);
  if (next.x !== before.x || next.y !== before.y || next.width !== before.width || next.height !== before.height) {
    remember(() => setCropSignal(before));
  }
}

export function dragCrop(next: Rect) {
  setCropSignal(next);
}

export function markUp(next: Shot) {
  batch(() => {
    setShot(next);
    setTool("pen");
    setCropSignal({ x: 0, y: 0, width: next.placement.width, height: next.placement.height });
  });
}

export function stopMarkup() {
  history.length = 0;
  strokes.clear();
  canvas = null;
  batch(() => {
    setShot(null);
    setUndoable(false);
  });
}

export function save() {
  const taken = shot();
  if (!taken) return;
  const [left, top] = taken.origin;
  const { x, y, width, height } = crop();
  const shown = [...strokes.values()].filter((stroke) => stroke.shown);
  const ordered = [...shown.filter((stroke) => stroke.tool.beneath), ...shown.filter((stroke) => !stroke.tool.beneath)];
  post("screenshot", {
    do: "take",
    quiet: locked() === true,
    serial: serial(),
    picture: taken.picture.picture,
    pointer: taken.pointer,
    area: { rect: [left + x, top + y, width, height], width: taken.width },
    strokes: ordered.map(({ tool: pen, samples }) => ({
      color: pen.color,
      width: pen.width,
      opacity: pen.opacity ?? 1,
      pressure: pen.pressure ?? false,
      points: samples.flatMap((sample) => [sample.x + left, sample.y + top, sample.pressure]),
    })),
  });
  close();
}
