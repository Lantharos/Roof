import { onKey, symbol, tw, type Accessor, type Child, type Key } from "@lantharos/adler";

import { accent } from "../../../../app/look/accent.ts";
import { palette } from "../../../../app/look/palette.ts";

const button = tw("h-[39px] w-0 grow items-center justify-center rounded-full bg-button hover:bg-button-hover active:bg-button-pressed");
const suggested = {
  ...tw("h-[39px] w-0 grow items-center justify-center rounded-full"),
  background: accent.button,
  hover: { background: accent.buttonHover },
  pressed: { background: accent.buttonPressed },
};
const unusable = tw("h-[39px] w-0 grow items-center justify-center rounded-full bg-button opacity-50");
const label = tw("text-sm font-medium text-ink");
const strongLabel = { ...tw("text-sm font-semibold"), color: accent.onButton };
const cards = {
  narrow: tw("w-[392px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0"),
  wide: tw("w-[420px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0"),
  roomy: tw("w-[458px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0"),
  report: tw("w-[576px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0"),
};

const SETTLED_MS = 750;
const opened = Date.now();

export interface Choice {
  label: string;
  pick: () => void;
  enabled?: () => boolean;
  suggested?: boolean;
}

export interface DialogProps {
  icon?: string;
  picture?: Child;
  title: string;
  description?: string;
  choices: Choice[] | Accessor<Choice[]>;
  size?: keyof typeof cards;
  dismiss?: () => void;
  options?: Child;
  children?: Child;
  takesKey?: (key: Key) => boolean;
}

const usable = (choice: Choice) => choice.enabled?.() ?? true;
const settled = () => Date.now() - opened >= SETTLED_MS;

/**
 * Asks for one of `choices`. Enter picks the suggested one, or else the first,
 * which turns down what's asked. Nothing can be picked right after the prompt
 * appears, when a key or click can still be meant for what's behind it.
 */
export function Dialog(props: DialogProps) {
  const choices = () => (typeof props.choices === "function" ? props.choices() : props.choices);
  onKey((key) => {
    if (props.takesKey?.(key) || !settled()) return;
    const listed = choices();
    if (key.key === "Escape") (props.dismiss ?? listed[0].pick)();
    const entered = listed.find((choice) => choice.suggested) ?? listed[0];
    if ((key.key === "Return" || key.key === "KP_Enter") && usable(entered)) entered.pick();
  });
  return (
    <view style={cards[props.size ?? "narrow"]}>
      <view class="flex-col gap-2">
        {props.picture ??
          (props.icon && (
            <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
              <image class="size-[22px]" src={symbol(props.icon)} fit="contain" tint={palette.ink} />
            </view>
          ))}
        <view class="text-[19px] font-semibold text-ink">{props.title}</view>
        {props.description ? <view class="text-sm text-muted">{props.description}</view> : null}
        {props.options}
      </view>
      {props.children}
      <view class="flex gap-3">
        {() =>
          choices().map((choice) => (
            <view style={() => (!usable(choice) ? unusable : choice.suggested ? suggested : button)} onClick={() => settled() && usable(choice) && choice.pick()}>
              <view style={choice.suggested ? strongLabel : label}>{choice.label}</view>
            </view>
          ))
        }
      </view>
    </view>
  );
}
