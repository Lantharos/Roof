import { createEffect, createSignal, inputSources, post, untrack } from "@lantharos/adler";

import { desktop } from "./feeds.ts";

const [order, setOrder] = createSignal<string[]>([]);

export const recent = order;

export function followRecent() {
  let seeded = false;
  createEffect(() => {
    const sources = inputSources();
    const saved = desktop()?.recentLayouts;
    if (!sources || !saved) return;
    untrack(() => {
      const known = (seeded ? order() : saved).filter((layout) => sources.layouts.includes(layout));
      const rest = sources.layouts.filter((layout) => !known.includes(layout));
      const active = sources.layouts[sources.current]!;
      const next = [active, ...[...known, ...rest].filter((layout) => layout !== active)];
      seeded = true;
      setOrder(next);
      if (JSON.stringify(next) !== JSON.stringify(saved)) post("recent", next);
    });
  });
}
