import { tw, type Key } from "@lantharos/adler";

import { CLOSE_MS } from "./linger.ts";
import type { Alert } from "./feeds.ts";
import { AlertView, answer } from "./view.tsx";

const RADIUS = 22;

const dim = tw("absolute inset-0 bg-sheet-dim starting:opacity-0");
const dimClosing = { ...tw("absolute inset-0 bg-sheet-dim opacity-0 ease-smooth"), settleDuration: CLOSE_MS };
const card = {
  ...tw("w-full max-w-[420px] flex-col gap-6 px-6 pb-6 starting:-translate-y-[160px] ease-arrive"),
  radius: RADIUS,
  margin: [-RADIUS, 0, 0, 0] as [number, number, number, number],
  padding: [24 + RADIUS, 24, 24, 24] as [number, number, number, number],
  boxShadow: { x: 0, y: 12, blur: 32, spread: 0, color: "#0000002e" },
};

export interface AlertSheetProps {
  alert: Alert;
  background: () => string;
  closing: () => boolean;
  take: (handler: (key: Key) => void) => void;
}

export function AlertSheet(props: AlertSheetProps) {
  let height = 0;
  const style = () => ({
    ...card,
    background: props.background(),
    ...(props.closing() ? { y: -height, settle: "smooth" as const, settleDuration: CLOSE_MS } : {}),
  });
  return (
    <view class="absolute inset-0 flex-col items-center px-6 overflow-hidden">
      <view style={() => (props.closing() ? dimClosing : dim)} />
      <view class="w-full flex-col items-center" onLayout={(_, measured) => measured && (height = measured)}>
        <AlertView alert={props.alert} answer={(index, field) => answer(props.alert, index, field)} take={props.take} style={style} />
      </view>
    </view>
  );
}
