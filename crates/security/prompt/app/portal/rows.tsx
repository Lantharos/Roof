import { symbol, tw, type Accessor, type Child } from "@lantharos/adler";
import { app } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import { Scroller } from "../../../../../app/controls/scroller.tsx";

const row = tw("min-h-12 shrink-0 flex items-center gap-3 px-3 py-2 rounded-xl hover:bg-hover active:bg-pressed");
const chosenRow = tw("min-h-12 shrink-0 flex items-center gap-3 px-3 py-2 rounded-xl bg-plate hover:bg-plate active:bg-pressed");
const filledRow = tw("min-h-12 shrink-0 flex items-center gap-3 px-3 py-2 rounded-xl bg-row hover:bg-hover active:bg-pressed");
const stillRow = tw("min-h-12 shrink-0 flex items-center gap-3 px-3 py-2 rounded-xl bg-row");

export interface RowProps {
  picture?: Child;
  title: string;
  subtitle?: string;
  chosen?: Accessor<boolean>;
  checks?: boolean;
  filled?: boolean;
  trailing?: Child;
  onClick?: () => void;
}

export function Row(props: RowProps) {
  const { chosen, onClick } = props;
  const style = () => {
    if (!onClick) return stillRow;
    if (chosen?.()) return chosenRow;
    return props.filled ? filledRow : row;
  };
  return (
    <view style={style} onClick={onClick}>
      {props.picture}
      <view class="grow flex-col gap-px min-w-0">
        <view class="text-sm font-medium text-ink truncate">{props.title}</view>
        {props.subtitle ? <view class="text-[13px] text-subtle truncate">{props.subtitle}</view> : null}
      </view>
      {props.checks &&
        (() => chosen?.() && <image class="size-4 shrink-0" src={symbol("object-select")} fit="contain" tint={palette.ink} />)}
      {props.trailing}
    </view>
  );
}

export function Glyph(props: { name: string }) {
  return <image class="size-7 shrink-0" src={symbol(props.name)} fit="contain" tint={palette.ink} />;
}

export function List(props: { children: Child }) {
  return (
    <view class="max-h-[308px] flex-col">
      <Scroller>
        <view class="flex-col gap-1">{props.children}</view>
      </Scroller>
    </view>
  );
}

export function named(appId: string): { subject: string; object: string } {
  if (!appId) return { subject: t("portal-unknown-app-subject"), object: t("portal-unknown-app-object") };
  const info = app(appId);
  const name = info.file ? info.name : appId;
  return { subject: name, object: name };
}
