import { outputs } from "@lantharos/adler/shell";

import { panelOutput } from "../../taskbar/frame/anchors.ts";
import type { Along, Edge } from "../../taskbar/frame/model.ts";
import { barWith } from "../../taskbar/frame/layout.ts";
import { layout } from "../../taskbar/frame/screens.ts";

const GAP = 12;
const EDGE_MARGIN = 12;
const FAR_MARGIN = 14;
const SIDES = { bottom: "top", top: "bottom", left: "right", right: "left" } as const;

export interface PanelPlace {
  side: Edge;
  align: Along;
  shift: number;
  gap: number;
}

export interface Touching {
  start: boolean;
  end: boolean;
}

export function panelSide(edge: Edge) {
  return SIDES[edge];
}

export function besideClock(): { side: Edge; gap: number } {
  const current = layout(panelOutput() ?? undefined);
  if (!current) return { side: "top", gap: GAP };
  const { edge, metrics } = barWith(current, "clock");
  return { side: panelSide(edge), gap: current.shown ? GAP + (metrics.thickness - metrics.button) / 2 : GAP };
}

export function onButton(edge: Edge): PanelPlace {
  return { side: panelSide(edge), align: "center", shift: 0, gap: GAP };
}

export function alongBar(edge: Edge, along: Along, touching: Touching): PanelPlace {
  const inset = along !== "center" && touching[along] ? EDGE_MARGIN : 0;
  return { side: panelSide(edge), align: along, shift: along === "end" ? -inset : inset, gap: GAP };
}

export function centredOnScreen(edge: Edge, middle: number, screenWidth: number): PanelPlace {
  return { side: panelSide(edge), align: "center", shift: Math.round(screenWidth / 2 - middle), gap: GAP };
}

export function besidePanel(place: PanelPlace): PanelPlace {
  const across = place.side === "left" || place.side === "right";
  const side = across ? place.side : place.align === "start" ? "right" : "left";
  const align = across ? place.align : place.side === "top" ? "end" : "start";
  return { side, align, shift: 0, gap: GAP };
}

export function panelRoom() {
  const screen = outputs().find((output) => output.id === panelOutput());
  const bars = layout(panelOutput() ?? undefined)?.bars.filter(({ vertical }) => !vertical) ?? [];
  const reserved = bars.reduce((sum, bar) => sum + bar.reserved, 0);
  return Math.max(0, (screen?.height ?? 0) - reserved - GAP - FAR_MARGIN);
}
