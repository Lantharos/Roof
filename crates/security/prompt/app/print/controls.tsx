import { symbol, tw, type Accessor, type Child } from "@lantharos/adler";
import { Caret, textCursor } from "../../../../../app/controls/text-input.tsx";

import { palette } from "../../../../../app/look/palette.ts";

export interface Segment<T extends string> {
  readonly value: T;
  readonly label: string;
}

const segment = tw("h-7 px-3 items-center justify-center rounded-full hover:bg-fill-8");
const chosenSegment = tw("h-7 px-3 items-center justify-center rounded-full bg-checked");
const label = tw("text-[13px] font-medium text-ink-72");
const chosenLabel = tw("text-[13px] font-medium text-ink");
const step = tw("size-8 items-center justify-center rounded-full bg-fill-7 hover:bg-fill-14 active:bg-fill-20");
const stuckStep = tw("size-8 items-center justify-center rounded-full bg-fill-7 opacity-40");
const entry = tw("h-9 flex items-center px-3.5 rounded-full bg-field hover:bg-field-hover overflow-hidden");
const typingEntry = tw("h-9 flex items-center px-3.5 rounded-full bg-field-pressed overflow-hidden");

export function Field(props: { label: string; children: Child }) {
  return (
    <view class="min-h-9 flex items-center gap-4">
      <view class="grow text-sm text-ink">{props.label}</view>
      {props.children}
    </view>
  );
}

export function Segments<T extends string>(props: { options: Segment<T>[]; chosen: Accessor<T>; choose: (value: T) => void }) {
  return (
    <view class="flex gap-0.5 p-[3px] rounded-full bg-fill-7">
      {props.options.map(({ value, label: text }) => (
        <view style={() => (props.chosen() === value ? chosenSegment : segment)} onClick={() => props.choose(value)}>
          <view style={() => (props.chosen() === value ? chosenLabel : label)}>{text}</view>
        </view>
      ))}
    </view>
  );
}

function Step(props: { icon: string; usable: Accessor<boolean>; press: () => void }) {
  return (
    <view style={() => (props.usable() ? step : stuckStep)} onClick={() => props.usable() && props.press()}>
      <image class="size-3.5" src={symbol(props.icon)} fit="contain" tint={palette.ink} />
    </view>
  );
}

export function Stepper(props: { value: Accessor<number>; most: number; set: (value: number) => void; count: Child }) {
  return (
    <view class="flex items-center gap-1">
      <Step icon="list-remove" usable={() => props.value() > 1} press={() => props.set(props.value() - 1)} />
      {props.count}
      <Step icon="list-add" usable={() => props.value() < props.most} press={() => props.set(props.value() + 1)} />
    </view>
  );
}

export function Entry(props: { text: Accessor<string>; hint?: string; typing: Accessor<boolean>; focus: () => void }) {
  return (
    <view style={() => (props.typing() ? typingEntry : entry)} onHover={textCursor()} onClick={props.focus}>
      {() => props.text() !== "" && <view class="text-[13px] font-medium text-ink truncate">{props.text}</view>}
      {() => props.typing() && <Caret watch={props.text} />}
      {() => props.text() === "" && props.hint && <view class="text-[13px] text-ink-55 truncate">{props.hint}</view>}
    </view>
  );
}

export function Pick(props: { label: Accessor<string>; open: () => void }) {
  return (
    <view class="h-8 flex items-center gap-1.5 pl-3.5 pr-2.5 rounded-full bg-fill-7 hover:bg-fill-14 active:bg-fill-20" onClick={props.open}>
      <view class="text-[13px] font-medium text-ink">{props.label}</view>
      <image class="size-3.5" src={symbol("pan-end")} fit="contain" tint={palette["ink-62"]} />
    </view>
  );
}
