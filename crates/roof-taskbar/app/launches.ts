import { after, createEffect, createSignal, launching } from "@lantharos/adler";

import { bare } from "./groups.ts";

const BOUNCE = 160;

const [lifted, setLifted] = createSignal<string[]>([]);

export { lifted };

export function bounceLaunches() {
  let known = new Set<string>();
  createEffect(() => {
    const starting = new Set(launching().map(bare));
    for (const key of starting) {
      if (known.has(key)) continue;
      setLifted((keys) => [...keys, key]);
      after(BOUNCE, () => setLifted((keys) => keys.filter((lift) => lift !== key)));
    }
    known = starting;
  });
}
