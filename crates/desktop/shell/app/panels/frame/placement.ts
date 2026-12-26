import { outputs } from "@lantharos/adler";

import { panelOutput } from "../../taskbar/frame/anchors.ts";
import type { Along, Edge } from "../../taskbar/frame/model.ts";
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

export function panelSide(edge: Edge = layout(panelOutput() ?? undefined)?.edge ?? "bottom") {
  return SIDES[edge];
}

export function panelGap() {
  const current = layout(panelOutput() ?? undefined);
  return current?.shown ? GAP + (current.metrics.thickness - current.metrics.button) / 2 : GAP;
}

export function onButton(edge: Edge): PanelPlace {
  return { side: panelSide(edge), align: "center", shift: 0, gap: panelGap() };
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
  return Math.max(0, (screen?.height ?? 0) - (layout(panelOutput() ?? undefined)?.reserved ?? 0) - GAP - FAR_MARGIN);
}
