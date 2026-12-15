import { onKey, symbol, tw, type Child } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";

const button = tw("h-[41px] grow items-center justify-center rounded-full bg-button hover:bg-button-hover active:bg-button-pressed");
const unusable = tw("h-[41px] grow items-center justify-center rounded-full bg-button opacity-50");

export interface Choice {
  label: string;
  pick: () => void;
  enabled?: () => boolean;
}

const usable = (choice: Choice) => choice.enabled?.() ?? true;

export function Dialog(props: { icon: string; title: string; description: string; choices: [Choice, Choice]; children?: Child }) {
  const [dismiss, confirm] = props.choices;
  onKey((key) => {
    if (key.key === "Escape") dismiss.pick();
    if (key.key === "Return" && usable(confirm)) confirm.pick();
  });
  return (
    <view class="w-[392px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0">
      <view class="flex-col gap-2">
        <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
          <image class="size-[22px]" src={symbol(props.icon)} fit="contain" tint={palette.ink} />
        </view>
        <view class="text-[19px] font-semibold text-ink">{props.title}</view>
        <view class="text-sm text-muted">{props.description}</view>
      </view>
      {props.children}
      <view class="flex gap-3">
        {props.choices.map((choice) => (
          <view style={() => (usable(choice) ? button : unusable)} onClick={() => usable(choice) && choice.pick()}>
            <view class="text-sm font-medium text-ink">{choice.label}</view>
          </view>
        ))}
      </view>
    </view>
  );
}
