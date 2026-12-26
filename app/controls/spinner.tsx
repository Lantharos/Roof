import { createSignal, every, onCleanup, type Color } from "@lantharos/adler";

import { palette } from "../look/palette.ts";

export function Spinner({ size, tint = palette.ink }: { size: number; tint?: Color }) {
  const [frame, turn] = createSignal(0);
  onCleanup(every(90, () => turn(step => (step + 1) % 8)));
  const dots = Array.from({ length: 8 }, (_, index) => {
    const angle = index * Math.PI / 4;
    const radius = size / 12;
    const offset = (x: number) => size / 2 + x * size * 0.38 - radius;
    return <view style={() => ({
      position: "absolute", inset: [offset(Math.sin(angle)), null, null, offset(Math.cos(angle))],
      width: radius * 2, height: radius * 2, radius, background: tint, opacity: 1 - (frame() - index + 8) % 8 / 9,
    })} />;
  });
  return <view class="relative" style={{ width: size, height: size }}>{dots}</view>;
}
