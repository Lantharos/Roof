import { createMemo, createSignal, type Accessor } from "@lantharos/adler";
import { outputs } from "@lantharos/adler/shell";

import { frameOf, type Bar } from "../frame/layout.ts";
import { idOf, layIslands, type IslandBox } from "../frame/model.ts";
import { layout } from "../frame/screens.ts";

export interface Laying {
  boxes: Accessor<IslandBox[]>;
  measured(id: string, length: number): void;
  room(bar: Bar): number;
}

const paddingOf = ({ metrics }: Bar) => metrics.thickness - metrics.button;

export function layOut(output: number): Laying {
  const [lengths, setLengths] = createSignal<Record<string, number | undefined>>({});
  const screen = createMemo(() => outputs().find((candidate) => candidate.id === output));
  const bars = () => layout(output)?.bars ?? [];
  const boxes = createMemo(() => {
    const shown = screen();
    if (!shown) return [];
    const known = lengths();
    const sized = bars()
      .filter((bar) => !bar.joined && bar.islands.every((island) => known[idOf(island)] !== undefined))
      .flatMap((bar) => bar.islands.flatMap((island) => {
        const id = idOf(island);
        return known[id] ? [{ id, spot: island.spot, length: known[id] + paddingOf(bar) }] : [];
      }));
    return layIslands(sized, bars().map(frameOf), shown);
  });
  return {
    boxes,
    measured: (id, length) => setLengths((known) => ({ ...known, [id]: length })),
    room(bar) {
      const shown = screen();
      if (!shown) return 0;
      const { margin } = bar.metrics;
      const known = lengths();
      const occupied = bar.islands.reduce((sum, island) => {
        const length = known[idOf(island)];
        return length ? sum + length + paddingOf(bar) + margin : sum;
      }, margin);
      const corners = bar.vertical ? bars().filter((other) => !other.vertical && !other.joined).reduce((sum, other) => sum + other.clearance, 0) : 0;
      return (bar.vertical ? shown.height : shown.width) - bar.ends[0] - bar.ends[1] - occupied - corners;
    },
  };
}
