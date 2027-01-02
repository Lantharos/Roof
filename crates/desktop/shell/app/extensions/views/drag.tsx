import { createMemo, createSignal, untrack, type Child } from "@lantharos/adler";
import { type LayerPlace } from "@lantharos/adler/shell";

interface Distance { dx: number; dy: number }

export function movingSurface(place: () => LayerPlace, drop: (distance: Distance) => void) {
  const [distance, set] = createSignal<Distance | null>(null);
  const moving = createMemo(() => distance() !== null);
  const preview = (): LayerPlace => {
    const offset = distance();
    const original = place();
    if (!offset) return original;
    const { dx, dy } = offset;
    const [top, , , left] = original.margin!;
    return { ...original, level: "overlay", margin: [top + dy, 0, 0, left + dx], input: false, keyboard: "none" };
  };
  return {
    drag: {
      move(dx: number, dy: number) {
        if (moving() || Math.hypot(dx, dy) >= 4) set({ dx: Math.round(dx), dy: Math.round(dy) });
      },
      end() {
        const offset = distance();
        if (offset) drop(offset);
        set(null);
      },
    },
    opacity: () => ({ opacity: moving() ? 0 : 1 }),
    copy: (render: () => Child) => <view>
      {() => moving() && <layer class="w-full h-full relative" place={preview}>{untrack(render)}</layer>}
    </view>,
  };
}
