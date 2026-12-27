import { createMemo, createSignal, outputs, type Accessor } from "@lantharos/adler";

import { frameOf, type Bar } from "../frame/layout.ts";
import { layIslands, type IslandBox, type Spot } from "../frame/model.ts";
import { layout } from "../frame/screens.ts";

export interface Laying {
  boxes: Accessor<IslandBox[]>;
  measured(spot: Spot, length: number): void;
  room(bar: Bar): number;
}

const paddingOf = ({ metrics }: Bar) => metrics.thickness - metrics.button;

export function layOut(output: number): Laying {
  const [lengths, setLengths] = createSignal<Partial<Record<Spot, number>>>({});
  const screen = createMemo(() => outputs().find((candidate) => candidate.id === output));
  const bars = () => layout(output)?.bars ?? [];
  const boxes = createMemo(() => {
    const shown = screen();
    if (!shown) return [];
    const known = lengths();
    const sized = bars()
      .filter((bar) => !bar.joined && bar.islands.every(({ spot }) => known[spot] !== undefined))
      .flatMap((bar) => bar.islands.flatMap(({ spot }) => (known[spot] ? [{ spot, length: known[spot] + paddingOf(bar) }] : [])));
    return layIslands(sized, bars().map(frameOf), shown);
  });
  return {
    boxes,
    measured: (spot, length) => setLengths((known) => ({ ...known, [spot]: length })),
    room(bar) {
      const shown = screen();
      if (!shown) return 0;
      const { margin } = bar.metrics;
      const known = lengths();
      const occupied = bar.islands.reduce((sum, { spot }) => sum + (known[spot] ?? 0) + paddingOf(bar) + margin, margin);
      const corners = bar.vertical ? bars().filter((other) => !other.vertical && !other.joined).reduce((sum, other) => sum + other.clearance, 0) : 0;
      return (bar.vertical ? shown.height : shown.width) - bar.ends[0] - bar.ends[1] - occupied - corners;
    },
  };
}
