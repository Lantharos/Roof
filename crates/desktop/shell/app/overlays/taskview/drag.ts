import { controlToplevel, createSignal } from "@lantharos/adler";

import { fullscreenWindows } from "../../windows/workspaces.ts";
import { contains } from "./grid.ts";
import type { Placed } from "./state.ts";
import { thumbnailRects } from "./strip-layout.ts";

interface Dragging {
  id: number;
  workspace: number | null;
  start: [number, number];
  offset: [number, number];
}

export const [dragging, setDragging] = createSignal<Dragging | null>(null);

export function startDrag(placed: Placed, x: number, y: number) {
  if (placed.window.fullscreen) return;
  setDragging({ id: placed.window.id, workspace: placed.window.workspace, start: [placed.slot.x + x, placed.slot.y + y], offset: [0, 0] });
}

export function moveDrag(dx: number, dy: number) {
  const drag = dragging();
  if (drag) setDragging({ ...drag, offset: [dx, dy] });
}

export function endDrag(drop: (drag: Dragging, target: number) => void) {
  const drag = dragging();
  setDragging(null);
  const target = drag && dropTarget(drag);
  if (drag && target !== null) drop(drag, target);
}

export function dropTarget(drag: Dragging): number | null {
  const x = drag.start[0] + drag.offset[0];
  const y = drag.start[1] + drag.offset[1];
  const index = thumbnailRects().findIndex((rect) => contains(rect, x, y));
  return index >= 0 && !fullscreenWindows().has(index) && drag.workspace !== null && drag.workspace !== index ? index : null;
}

export function dropWindow(drag: Dragging, target: number) {
  controlToplevel(drag.id, `workspace:${target}`);
}
