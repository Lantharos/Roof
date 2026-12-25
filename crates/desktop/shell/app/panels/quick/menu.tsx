import { tw, type Child } from "@lantharos/adler";

import { Stop } from "../../../../../../app/focus/stop.tsx";
import { Glyph } from "../../glyph.tsx";

const box = tw("w-full flex-col p-3.5 rounded-[14px] bg-fill-6 starting:opacity-0 starting:-translate-y-2");
const badge = tw("size-10 flex items-center justify-center rounded-full bg-fill-12");
const badgeOn = tw("size-10 flex items-center justify-center rounded-full bg-fill-26");
const item = tw("flex items-center gap-2 px-2.5 py-[9px] rounded-[10px] hover:bg-fill-16 active:bg-fill-16");
const ornamented = tw("flex items-center gap-2 pl-[33px] pr-2.5 py-[9px] rounded-[10px] hover:bg-fill-16 active:bg-fill-16");

export function ToggleMenu(props: { icon: string; title: string; on?: () => boolean; children: Child }) {
  return (
    <view style={box}>
      <view class="flex items-center gap-3 pb-2.5">
        <view style={() => (props.on?.() ? badgeOn : badge)}>
          <Glyph name={props.icon} />
        </view>
        <view class="text-lg font-bold text-ink">{props.title}</view>
      </view>
      {props.children}
    </view>
  );
}

export function PlainMenu(props: { children: Child }) {
  return <view style={box}>{props.children}</view>;
}

export function MenuItem(props: { icon?: () => string | null; label: () => string; checked?: () => boolean; ornament?: boolean; run: () => void }) {
  return (
    <Stop role="menuitem" style={props.ornament ? ornamented : item} label={props.label} checked={props.checked} press={props.run}>
      {() => {
        const icon = props.icon?.();
        return icon && <Glyph name={icon} />;
      }}
      <view class="text-sm text-ink truncate">{props.label}</view>
      {() => props.checked?.() && <Glyph name="object-select" />}
    </Stop>
  );
}

export function MenuSeparator() {
  return <view class="h-px mx-2.5 my-1.5 bg-fill-12" />;
}

export function MenuNote(props: { text: () => string }) {
  return <view class="px-2.5 py-2 text-[13px] text-ink-65">{props.text}</view>;
}
