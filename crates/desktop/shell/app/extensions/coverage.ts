import { createMemo, displaysOn, outputs, windowsOver, type Area, type Output } from "@lantharos/adler";
import { locked } from "../feeds.ts";
import { layout, shownOutputs } from "../taskbar/frame/screens.ts";

export function uncovered(area: Area, windows: Area[]) {
  let pieces = [area];
  for (const rect of windows) {
    pieces = pieces.flatMap(({ x, y, width, height }) => {
      const left = Math.max(x, rect.x);
      const top = Math.max(y, rect.y);
      const right = Math.min(x + width, rect.x + rect.width);
      const bottom = Math.min(y + height, rect.y + rect.height);
      if (right <= left || bottom <= top) return [{ x, y, width, height }];
      return [
        { x, y, width, height: top - y },
        { x, y: bottom, width, height: y + height - bottom },
        { x, y: top, width: left - x, height: bottom - top },
        { x: right, y: top, width: x + width - right, height: bottom - top },
      ].filter(piece => piece.width && piece.height);
    });
    if (!pieces.length) return false;
  }
  return true;
}

function workArea(screen: Output) {
  const { width, height } = screen;
  const bar = layout();
  if (!bar?.shown || bar.autoHide !== "never" || !shownOutputs().includes(screen)) return { x: 0, y: 0, width, height };
  const { edge, reserved, vertical } = bar;
  return {
    x: edge === "left" ? reserved : 0,
    y: edge === "top" ? reserved : 0,
    width: vertical ? width - reserved : width,
    height: vertical ? height : height - reserved,
  };
}

export function watchWallpaper() {
  const covered = createMemo(() => outputs().map(screen => {
    const area = createMemo(() => workArea(screen));
    const windows = windowsOver(() => screen.id, area);
    return createMemo(() => !uncovered(area(), windows()));
  }));
  return createMemo(() => displaysOn() && !locked() && covered().some(hidden => !hidden()));
}
