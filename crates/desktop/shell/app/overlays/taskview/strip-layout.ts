import { createMemo } from "@lantharos/adler";
import { workspaces } from "@lantharos/adler/shell";

import type { Rect } from "./grid.ts";
import { ITEM_GAP, ITEM_HEIGHT, ITEM_PADDING, screenOutput, stripTop, THUMBNAIL_HEIGHT } from "./screen.ts";

export const thumbnailWidth = createMemo(() => {
  const screen = screenOutput();
  if (!screen) return 0;
  const available = Math.floor((screen.width - ITEM_GAP) / workspaces().count) - ITEM_GAP - 2 * ITEM_PADDING;
  return Math.max(1, Math.min(available, Math.round((THUMBNAIL_HEIGHT * screen.width) / screen.height)));
});

export const thumbnailHeight = createMemo(() => {
  const screen = screenOutput();
  return screen ? Math.round(thumbnailWidth() * screen.height / screen.width) : 0;
});

export type ThumbnailRect = Rect & { index: number };

export const thumbnailRects = createMemo<ThumbnailRect[]>(() => {
  const screen = screenOutput();
  if (!screen) return [];
  const count = workspaces().count;
  const width = thumbnailWidth() + 2 * ITEM_PADDING;
  const total = count * width + (count - 1) * ITEM_GAP;
  const left = Math.round((screen.width - total) / 2);
  return Array.from({ length: count }, (_, index) => ({ index, x: left + index * (width + ITEM_GAP), y: stripTop(), width, height: ITEM_HEIGHT }));
});
