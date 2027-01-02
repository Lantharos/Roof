import type { LayerPlace } from "@lantharos/adler/shell";

import type { Edge, Ends } from "./model.ts";

const SIDES: Record<Edge, Edge[]> = {
  bottom: ["bottom", "left", "right"],
  top: ["top", "left", "right"],
  left: ["left", "top", "bottom"],
  right: ["right", "top", "bottom"],
};

const OPPOSITE: Record<Edge, Edge> = { bottom: "top", top: "bottom", left: "right", right: "left" };

export const vertical = (edge: Edge) => edge === "left" || edge === "right";
export const outward = (edge: Edge) => (edge === "bottom" || edge === "right" ? 1 : -1);

export const HEADROOM = 20;

const ORDER: Edge[] = ["top", "right", "bottom", "left"];

export function aside(edge: Edge, margin: number): [number, number, number, number] {
  return ORDER.map((side) => (side === edge ? 0 : margin)) as [number, number, number, number];
}

export function onEdge(edge: Edge, margin: number): [number, number, number, number] {
  return ORDER.map((side) => (side === edge ? margin : 0)) as [number, number, number, number];
}

export function above(edge: Edge): [number, number, number, number] {
  return onEdge(OPPOSITE[edge], HEADROOM);
}

export function within(edge: Edge, [start, end]: Ends): [number, number, number, number] {
  return vertical(edge) ? [start, 0, end, 0] : [0, end, 0, start];
}

export function alongEdge(output: number, edge: Edge, depth: number, margin: number, extra: Partial<LayerPlace> = {}): LayerPlace {
  return {
    output,
    anchor: SIDES[edge],
    width: vertical(edge) ? depth + margin : 0,
    height: vertical(edge) ? 0 : depth + margin,
    exclusiveZone: -1,
    margin: aside(edge, margin),
    ...extra,
  };
}

export function away(edge: Edge, distance: number): { x?: number; y?: number } {
  switch (edge) {
    case "bottom":
      return { y: distance };
    case "top":
      return { y: -distance };
    case "left":
      return { x: -distance };
    case "right":
      return { x: distance };
  }
}
