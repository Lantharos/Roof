import { createMemo, createSignal } from "@lantharos/adler";
import { outputs } from "@lantharos/adler/shell";

export const THUMBNAIL_HEIGHT = 84;
export const ITEM_PADDING = 6;
export const LABEL_HEIGHT = 16;
export const ITEM_GAP = 12;
export const ITEM_HEIGHT = ITEM_PADDING * 3 + THUMBNAIL_HEIGHT + LABEL_HEIGHT;
const STRIP_GAP = 20;

const [cornerOutput, setCornerOutput] = createSignal<string | undefined>(undefined);
export { setCornerOutput };

export const screenOutput = createMemo(() => {
  const name = cornerOutput();
  return outputs().find((output) => output.name === name) ?? outputs().find((output) => output.main);
});

export const stripTop = createMemo(() => (screenOutput()?.height ?? 0) - ITEM_HEIGHT - STRIP_GAP);
