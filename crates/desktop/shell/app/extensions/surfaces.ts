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

export type PanelKind = "quick-settings" | "gust" | "notifications";

interface PanelSurface {
  kind: PanelKind;
  output: string;
  width: number;
  height: number;
  radius: number;
}

const [panels, setPanels] = createSignal<PanelSurface[]>([]);
export { panels };

export function trackPanel(kind: PanelKind, output: () => number | null | undefined) {
  const [size, resize] = createSignal<{ width: number; height: number } | null>(null);
  createEffect(() => {
    const screen = outputs().find(item => item.id === output());
    const measured = size();
    if (!screen || !measured) return;
    const panel = { ...measured, output: screen.name, kind, radius: 24 };
    setPanels(current => [...current, panel]);
    onCleanup(() => setPanels(current => current.filter(item => item !== panel)));
  });
  return (width: number, height: number) => resize({ width, height });
}
