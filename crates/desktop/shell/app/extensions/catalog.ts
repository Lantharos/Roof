import { createMemo, feed } from "@lantharos/adler";
import type { Control } from "./state.ts";

export const controls = feed<Control[]>("extensions");
export const taskbarKeys = createMemo(() =>
  JSON.stringify((controls() ?? []).filter(item => item.kind === "element" && item.shown).map(item => item.id)),
);
