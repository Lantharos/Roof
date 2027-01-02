import { onKey, type Key } from "@lantharos/adler";
import { outputs } from "@lantharos/adler/shell";

import { area, capture, cast, close, draw, mainOutput, mode, pointer, resetArea, setArea, setCast, setDraw, setMode, setPointer } from "./state.ts";

const STEP = 5;
const FINE_STEP = 1;
const ACTIVATE = new Set(["Return", "KP_Enter", "space"]);
const ARROWS: Record<string, [number, number]> = { Left: [-1, 0], Right: [1, 0], Up: [0, -1], Down: [0, 1] };

function step(key: Key, horizontal: boolean) {
  if (key.ctrl) return FINE_STEP;
  if (!key.shift) return STEP;
  const output = mainOutput();
  return output ? (horizontal ? output.width : output.height) : STEP;
}

function nudge(key: Key, [dx, dy]: [number, number]) {
  const selected = area();
  const output = outputs().find((listed) => listed.id === selected?.output);
  if (!selected || !output || mode() !== "area") return;
  const amount = step(key, dx !== 0);
  if (key.alt) {
    const x = Math.min(Math.max(selected.x + dx * amount, 0), output.width - selected.width);
    const y = Math.min(Math.max(selected.y + dy * amount, 0), output.height - selected.height);
    setArea({ ...selected, x, y });
    return;
  }
  const width = Math.min(Math.max(selected.width + dx * amount, 1), output.width - selected.x);
  const height = Math.min(Math.max(selected.height + dy * amount, 1), output.height - selected.y);
  setArea({ ...selected, width, height });
}

const LETTERS: Record<string, () => void> = {
  s: () => setMode("area"),
  c: () => setMode("screen"),
  w: () => setMode("window"),
  v: () => setCast(!cast()),
  p: () => setPointer(!pointer()),
  d: () => cast() || setDraw(!draw()),
  r: resetArea,
};

export function followKeys() {
  onKey((key) => {
    if (key.key === "Escape") return close();
    if (ACTIVATE.has(key.key) || (key.ctrl && key.key.toLowerCase() === "c")) return capture();
    const arrow = ARROWS[key.key];
    if (arrow) return nudge(key, arrow);
    if (!key.ctrl && !key.alt && !key.logo) LETTERS[key.key.toLowerCase()]?.();
  });
}
