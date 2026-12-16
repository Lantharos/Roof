import { createMemo, outputs } from "@lantharos/adler";

export const THUMBNAIL_HEIGHT = 84;
export const ITEM_PADDING = 6;
export const LABEL_HEIGHT = 16;
export const ITEM_GAP = 12;
export const ITEM_HEIGHT = ITEM_PADDING * 3 + THUMBNAIL_HEIGHT + LABEL_HEIGHT;
const STRIP_GAP = 20;

export const screenOutput = createMemo(() => outputs().find((output) => output.main));

export const stripTop = createMemo(() => (screenOutput()?.height ?? 0) - ITEM_HEIGHT - STRIP_GAP);
