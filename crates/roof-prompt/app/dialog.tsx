import { onKey, symbol, tw, type Accessor, type Child } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";

const button = tw("h-[41px] grow items-center justify-center rounded-full bg-button hover:bg-button-hover active:bg-button-pressed");
const unusable = tw("h-[41px] grow items-center justify-center rounded-full bg-button opacity-50");
const card = tw("w-[392px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0");
const wideCard = tw("w-[420px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0");

export interface Choice {
  label: string;
  pick: () => void;
  enabled?: () => boolean;
}

export interface DialogProps {
  icon: string;
  title: string;
  description?: string;
  choices: Choice[] | Accessor<Choice[]>;
  wide?: boolean;
  children?: Child;
}

const usable = (choice: Choice) => choice.enabled?.() ?? true;

export function Dialog(props: DialogProps) {
  const choices = () => (typeof props.choices === "function" ? props.choices() : props.choices);
  onKey((key) => {
    const listed = choices();
    const confirm = listed[listed.length - 1];
    if (key.key === "Escape") listed[0].pick();
    if ((key.key === "Return" || key.key === "KP_Enter") && usable(confirm)) confirm.pick();
  });
  return (
    <view style={props.wide ? wideCard : card}>
      <view class="flex-col gap-2">
        <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
          <image class="size-[22px]" src={symbol(props.icon)} fit="contain" tint={palette.ink} />
        </view>
        <view class="text-[19px] font-semibold text-ink">{props.title}</view>
        {props.description ? <view class="text-sm text-muted">{props.description}</view> : null}
      </view>
      {props.children}
      <view class="flex gap-3">
        {() =>
          choices().map((choice) => (
            <view style={() => (usable(choice) ? button : unusable)} onClick={() => usable(choice) && choice.pick()}>
              <view class="text-sm font-medium text-ink">{choice.label}</view>
            </view>
          ))
        }
      </view>
    </view>
  );
}
