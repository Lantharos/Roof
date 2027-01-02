import { createEffect, createSignal, untrack } from "@lantharos/adler";
import { inputSources, post } from "@lantharos/adler/shell";

import { sourceKey } from "../../../../../../../app/input/layouts.ts";
import { desktop } from "./feeds.ts";

const [order, setOrder] = createSignal<string[]>([]);

export const recent = order;

export function followRecentSources() {
  let seeded = false;
  createEffect(() => {
    const sources = inputSources();
    const saved = desktop()?.recentSources;
    if (!sources || !saved) return;
    untrack(() => {
      const chosen = sources.sources.map((source) => sourceKey(source.type, source.id));
      const savedKeys = saved.map(([type, id]) => sourceKey(type, id));
      const known = (seeded ? order() : savedKeys).filter((key) => chosen.includes(key));
      const rest = chosen.filter((key) => !known.includes(key));
      const active = chosen[sources.current]!;
      const next = [active, ...[...known, ...rest].filter((key) => key !== active)];
      seeded = true;
      setOrder(next);
      if (JSON.stringify(next) !== JSON.stringify(savedKeys)) {
        post("recent", next.map((key) => sources.sources[chosen.indexOf(key)]!).map((source) => [source.type, source.id]));
      }
    });
  });
}
