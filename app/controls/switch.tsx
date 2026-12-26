import type { Accessor } from "@lantharos/adler";

import { accent } from "../look/accent.ts";
import { palette } from "../look/palette.ts";

export function Switch(props: { on: Accessor<boolean> }) {
  return (
    <view class="flex items-center rounded-full p-0.5" style={() => ({ width: 34, height: 20, background: props.on() ? accent.button : palette.plate })}>
      <view class="size-4 rounded-full" style={() => ({ x: props.on() ? 14 : 0, background: props.on() ? accent.onButton : "#ffffff", settle: "smooth" })} />
    </view>
  );
}
