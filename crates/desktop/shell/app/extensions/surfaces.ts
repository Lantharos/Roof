import { createEffect, createSignal, onCleanup, outputs } from "@lantharos/adler";

import type { Box } from "../taskbar/frame/geometry.ts";
import type { Edge } from "../taskbar/frame/model.ts";

interface Outline extends Box {
  id: string;
  output: string;
  edge: Edge;
  radii: number[];
}

const [regions, setRegions] = createSignal<Record<string, Outline>>({});
export const surfaces = () => Object.values(regions());

export function trackBar(output: number, key: string, edge: Edge, radius: number, read: () => Box | undefined) {
  const id = "taskbar-" + output + "-" + key;
  createEffect(() => {
    const box = read();
    const screen = outputs().find(item => item.id === output);
    if (!box || !screen) return;
    setRegions(current => ({ ...current, [id]: { ...box, id, edge, output: screen.name, radii: [radius, radius, radius, radius] } }));
    onCleanup(() => setRegions(({ [id]: removed, ...others }) => others));
  });
}
