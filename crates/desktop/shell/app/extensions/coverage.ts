import { createMemo } from "@lantharos/adler";
import { displaysOn, outputs, windowsOver, type Area } from "@lantharos/adler/shell";
import { locked } from "../feeds.ts";
import { workArea } from "../taskbar/frame/screens.ts";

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

export function watchWallpaper() {
  const covered = createMemo(() => outputs().map(screen => {
    const area = createMemo(() => workArea(screen));
    const windows = windowsOver(() => screen.id, area);
    return createMemo(() => !uncovered(area(), windows()));
  }));
  return createMemo(() => displaysOn() && !locked() && covered().some(hidden => !hidden()));
}
