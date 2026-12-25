import { createEffect, createMemo, createSignal, feed, post } from "@lantharos/adler";
import type { Control } from "./state.ts";

interface Views {
  whole: boolean;
  changed: Control[];
  removed: number[];
  actions: object[];
}

const views = feed<Views>("extensions");
const [controls, setControls] = createSignal<Control[] | undefined>(undefined);
export { controls };

createEffect(() => {
  const update = views();
  if (!update) return;
  if (update.whole || update.changed.length || update.removed.length) setControls(previous => {
    const kept = new Map(update.whole ? [] : previous?.map(item => [item.control, item]));
    for (const control of update.removed) kept.delete(control);
    for (const item of update.changed) kept.set(item.control, item);
    return [...kept.values()];
  });
  for (const request of update.actions) post("quick", request);
});

export const taskbarKeys = createMemo(() =>
  JSON.stringify((controls() ?? []).filter(item => item.kind === "element" && item.shown).map(item => item.id)),
);
