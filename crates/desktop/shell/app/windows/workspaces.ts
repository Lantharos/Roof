import { createMemo } from "@lantharos/adler";
import { toplevels, workspaces, type Toplevel } from "@lantharos/adler/shell";

export const fullscreenWindows = createMemo(() => {
  const spaces = new Map<number, Toplevel>();
  for (const window of toplevels()) {
    if (window.fullscreen && window.workspace !== null) spaces.set(window.workspace, window);
  }
  return spaces;
});

export function desktopNumber(index: number) {
  let number = index + 1;
  for (const space of fullscreenWindows().keys()) if (space <= index) number--;
  return number;
}

export function adjacentDesktop(index: number, step: number) {
  let target = index + step;
  while (fullscreenWindows().has(target)) target += step;
  return target >= 0 && target < workspaces().count ? target : null;
}
