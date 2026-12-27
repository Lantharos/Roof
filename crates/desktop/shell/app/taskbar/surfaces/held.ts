import { after, createEffect, createSignal, onCleanup, untrack, type Accessor } from "@lantharos/adler";

import { FADE_OUT_MS, fadeOf, type Fade } from "./fade.ts";

export interface Held<T> {
  shown: Accessor<T | null | undefined>;
  fade(): Fade;
}

export function held<T>(source: Accessor<T | null | undefined>, kindOf: (value: T) => string): Held<T> {
  const [shown, setShown] = createSignal(untrack(source));
  const [leaving, setLeaving] = createSignal(false);
  let swapped = false;
  let stopFade = () => {};
  createEffect(() => {
    const next = source();
    if (untrack(leaving)) return;
    const current = untrack(shown);
    if (!current || (next && kindOf(current) === kindOf(next))) {
      swapped ||= current === null;
      setShown(next);
      return;
    }
    setLeaving(true);
    stopFade = after(FADE_OUT_MS, () => {
      swapped = true;
      setLeaving(false);
      setShown(source());
    });
  });
  onCleanup(() => stopFade());
  return { shown, fade: () => fadeOf(leaving, swapped) };
}
