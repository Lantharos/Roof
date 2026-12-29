import { createMemo, createSignal, every, onCleanup } from "@lantharos/adler";

import { palette } from "../../../../../../app/look/palette.ts";

const SWEEP = 0.35;
const SWEEP_MS = 1100;
const FULL = 100;

function Sweep() {
  const [width, setWidth] = createSignal(0);
  const [far, setFar] = createSignal(true);
  onCleanup(every(SWEEP_MS, () => setFar(!far())));
  return (
    <view class="relative w-full h-full" onLayout={(measured) => setWidth(measured)}>
      <view
        style={() => ({
          position: "absolute",
          inset: [0, null, null, 0],
          width: `${SWEEP * 100}%`,
          height: "100%",
          radius: 999,
          background: palette.ink,
          x: far() ? width() * (1 - SWEEP) : 0,
          starting: { x: 0 },
          settle: "smooth",
          settleDuration: SWEEP_MS,
        })}
      />
    </view>
  );
}

export function ProgressBar(props: { progress: () => number | null }) {
  const sweeping = createMemo(() => props.progress() === null);
  return (
    <view class="w-full h-1.5 rounded-full bg-fill-24 overflow-hidden">
      {() => (sweeping() ? <Sweep /> : <view style={() => ({ width: `${(props.progress() ?? 0) * 100}%`, height: "100%", radius: 999, background: palette.ink })} />)}
    </view>
  );
}

export function InkBar(props: { level: number; colors: string[] }) {
  const fraction = props.level >= 0 ? props.level / FULL : 0;
  return (
    <view class="w-full h-1 rounded-full bg-fill-12">
      <view style={{ width: `${fraction * 100}%`, height: "100%", direction: "row", radius: 999, clip: true }}>
        {props.colors.map((color) => (
          <view style={{ grow: 1, height: "100%", background: color }} />
        ))}
      </view>
    </view>
  );
}
