import { tw } from "@lantharos/adler";

import type { Alert } from "./feeds.ts";
import { AlertView } from "./view.tsx";

const RADIUS = 22;

const dim = tw("absolute inset-0 bg-sheet-dim starting:opacity-0");
const card = {
  ...tw("w-full max-w-[420px] flex-col gap-6 px-6 pb-6 bg-bar starting:-translate-y-[160px] ease-arrive"),
  radius: RADIUS,
  margin: [-RADIUS, 0, 0, 0] as [number, number, number, number],
  padding: [24 + RADIUS, 24, 24, 24] as [number, number, number, number],
};

export function AlertSheet(props: { alert: Alert; listening: () => boolean }) {
  return (
    <view class="absolute inset-0 flex-col items-center px-6 overflow-hidden">
      <view style={dim} />
      <AlertView alert={props.alert} listening={props.listening} style={card} />
    </view>
  );
}
