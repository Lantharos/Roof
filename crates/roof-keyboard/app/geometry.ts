import { createMemo, screen } from "@lantharos/adler";

import type { ModelLevel } from "./feeds.ts";

export const MARGIN = 8;
export const PADDING = 8;
export const GAP = 6;

export const height = createMemo(() => {
  const { width, height } = screen();
  const share = width > height ? height / 3 : height / 4;
  return Math.round(Math.min(share, height / 2));
});

export const keysWidth = () => screen().width - 2 * (MARGIN + PADDING);
export const keysHeight = () => height() - 2 * PADDING;

export function columns(level: ModelLevel): number {
  return Math.max(...level.rows.map((row) => row.reduce((sum, key) => sum + (key.leftOffset ?? 0) + (key.width ?? 1), 0)));
}

export function unitFor(level: ModelLevel): number {
  return Math.min(keysWidth() / columns(level), keysHeight() / level.rows.length);
}
