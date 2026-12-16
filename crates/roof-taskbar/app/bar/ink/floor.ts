import { createMemo, feed, outputs } from "@lantharos/adler";

import type { Edge } from "../arrangement/model.ts";
import { layout, primaryOutput } from "../frame/screens.ts";
import { contrast, toneOf, type Rgb } from "./color.ts";

const FLOOR_SHARE = 0.07;
const EXTREME_SHARE = 0.1;
const BUSY_CONTRAST = 1.5;
const BUSY_SHARE = 0.15;

export interface Floor {
  color: Rgb;
  extremes: Rgb[];
  busy: boolean;
}

const samples = feed<number[]>("floor");

const average = (colors: Rgb[]) => colors.reduce((sum, color) => sum.map((value, channel) => value + color[channel]! / colors.length) as Rgb, [0, 0, 0] as Rgb);

function extremes(colors: Rgb[]): Rgb[] {
  const byTone = colors.map((color) => ({ color, tone: toneOf(color) })).sort((a, b) => a.tone - b.tone);
  const offset = Math.floor((byTone.length - 1) * EXTREME_SHARE);
  return [byTone[offset]!.color, byTone[byTone.length - 1 - offset]!.color];
}

function along(grid: Rgb[][], edge: Edge, share: number): Rgb[] {
  const size = grid.length;
  const depth = Math.max(1, Math.round(size * share));
  const layers = Array.from({ length: depth }, (_, layer) => layer);
  const steps = Array.from({ length: size }, (_, step) => step);
  switch (edge) {
    case "bottom":
      return steps.flatMap((column) => layers.map((layer) => grid[size - 1 - layer]![column]!));
    case "top":
      return steps.flatMap((column) => layers.map((layer) => grid[layer]![column]!));
    case "left":
      return steps.flatMap((row) => layers.map((layer) => grid[row]![layer]!));
    case "right":
      return steps.flatMap((row) => layers.map((layer) => grid[row]![size - 1 - layer]!));
  }
}

const grid = createMemo<Rgb[][]>(() => {
  const channels = samples() ?? [];
  const size = Math.round(Math.sqrt(channels.length / 3));
  return Array.from({ length: size }, (_, row) =>
    Array.from({ length: size }, (_, column) => {
      const at = (row * size + column) * 3;
      return [channels[at]!, channels[at + 1]!, channels[at + 2]!] as Rgb;
    }),
  );
});

export const floor = createMemo<Floor | null>(() => {
  const cells = grid();
  const screen = outputs().find((output) => output.id === primaryOutput()?.id);
  const edge = layout()?.edge ?? "bottom";
  if (!cells.length || !screen) return null;
  const share = edge === "left" || edge === "right" ? (FLOOR_SHARE * screen.height) / screen.width : FLOOR_SHARE;
  const band = along(cells, edge, share);
  const color = average(band);
  return {
    color,
    extremes: extremes(band),
    busy: band.filter((sample) => contrast(sample, color) >= BUSY_CONTRAST).length > band.length * BUSY_SHARE,
  };
});
