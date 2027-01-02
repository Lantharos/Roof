import { createEffect, createMemo, onCleanup, onKey } from "@lantharos/adler";
import { shortcut } from "@lantharos/adler/shell";

import { desktop } from "../../feeds.ts";
import { followSwipes } from "./swipes.ts";
import { activate, closeWindow } from "./card.tsx";
import { closeTaskView, focused, opened, placed, progress, setFocused, toggleTaskView } from "./state.ts";
import { isEnter } from "../../../../../../app/input/keys.ts";

const DIRECTIONS: Record<string, [number, number]> = { Left: [-1, 0], Right: [1, 0], Up: [0, -1], Down: [0, 1] };

function centre(index: number): [number, number] {
  const { slot } = placed()[index]!;
  return [slot.x + slot.width / 2, slot.y + slot.height / 2];
}

function nearest([dx, dy]: [number, number]): number {
  const cards = placed();
  if (cards.length === 0) return 0;
  const current = Math.min(focused(), cards.length - 1);
  const [x, y] = centre(current);
  let best = current;
  let bestDistance = Infinity;
  cards.forEach((_, index) => {
    const [cx, cy] = centre(index);
    const along = (cx - x) * dx + (cy - y) * dy;
    if (index === current || along <= 0) return;
    const distance = Math.hypot(cx - x, cy - y) + Math.abs((cx - x) * dy + (cy - y) * dx);
    if (distance < bestDistance) [best, bestDistance] = [index, distance];
  });
  return best;
}

export function followTaskViewKeys() {
  followSwipes();
  onKey((key) => {
    if (!opened() || progress() === 0) return;
    const count = placed().length;
    const chosen = placed()[focused()];
    const direction = DIRECTIONS[key.key];
    if (direction) setFocused(nearest(direction));
    else if (key.key === "Tab" || key.key === "ISO_Left_Tab") setFocused((focused() + (key.shift ? -1 : 1) + count) % Math.max(count, 1));
    else if (key.key === "Escape") closeTaskView();
    else if ((isEnter(key) || key.key === "space") && chosen) activate(chosen);
    else if (key.key === "Delete" && chosen) closeWindow(chosen);
  });
  const keys = createMemo(() => JSON.stringify(desktop()?.keys.taskView ?? []));
  createEffect(() => {
    for (const accelerator of JSON.parse(keys()) as string[]) onCleanup(shortcut(accelerator, { pressed: toggleTaskView }));
  });
}
