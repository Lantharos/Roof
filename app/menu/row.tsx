import { symbol, tw, type Child } from "@lantharos/adler";

import { palette } from "../look/palette.ts";
import type { MenuIcon } from "./entries.ts";

const idle = tw("flex items-center gap-2.5 px-2.5 py-[9px] rounded-xl hover:bg-menu-hover active:bg-menu-pressed");
const lit = tw("flex items-center gap-2.5 px-2.5 py-[9px] rounded-xl bg-menu-hover active:bg-menu-pressed");
const disabled = tw("flex items-center gap-2.5 px-2.5 py-[9px] rounded-xl opacity-[0.43]");

export interface RowProps {
  label: string;
  detail?: string;
  enabled: boolean;
  lit: () => boolean;
  leading?: MenuIcon | null;
  trailing?: string;
  onClick: () => void;
  submenu?: () => Child;
}

function Slot(props: { icon: MenuIcon | null }) {
  const icon = props.icon;
  if (!icon) return <view class="size-4" />;
  return icon.symbolic ? (
    <image class="size-4" src={icon.src} fit="contain" tint={palette["menu-ink"]} />
  ) : (
    <image class="size-4" src={icon.src} fit="contain" />
  );
}

export function Row(props: RowProps) {
  const style = () => (!props.enabled ? disabled : props.lit() ? lit : idle);
  return (
    <view style={style} onClick={() => props.enabled && props.onClick()}>
      {props.leading !== undefined && <Slot icon={props.leading} />}
      <view class="grow text-[13px] font-medium text-menu-ink">{props.label}</view>
      {props.detail && <view class="text-xs font-medium text-menu-ink/55">{props.detail}</view>}
      {props.trailing && <Slot icon={{ src: symbol(props.trailing), symbolic: true }} />}
      {props.submenu}
    </view>
  );
}

export function Separator() {
  return <view class="h-px mx-2 my-1 bg-menu-line" />;
}

export function glyph(name: string): MenuIcon {
  return { src: symbol(name), symbolic: true };
}
