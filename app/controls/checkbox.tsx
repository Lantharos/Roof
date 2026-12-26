import { symbol, tw, type Accessor } from "@lantharos/adler";

import { accent } from "../look/accent.ts";

const row = tw("group flex items-center gap-[11px] py-1.5");
const box = tw("size-5 items-center justify-center rounded-md border-2 border-check-border bg-check group-hover:bg-check-hover");
const ticked = {
  ...tw("size-5 items-center justify-center rounded-md"),
  background: accent.button,
  groupHover: { background: accent.buttonHover },
};

export function Checkbox(props: { label: string; checked: Accessor<boolean>; toggle: () => void }) {
  return (
    <view style={row} onClick={props.toggle}>
      <view style={() => (props.checked() ? ticked : box)}>
        {() => props.checked() && <image class="size-3.5" src={symbol("object-select")} fit="contain" tint={accent.onButton} />}
      </view>
      <view class="text-sm text-ink">{props.label}</view>
    </view>
  );
}
