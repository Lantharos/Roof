import { createMemo, symbol, tw, type Style } from "@lantharos/adler";
import { controlToplevel } from "@lantharos/adler/shell";

import { palette } from "../../../../../../app/look/palette.ts";
import type { Group } from "../dock/groups.ts";

const PREVIEW_HEIGHT = 116;

const appIcon: Style = { width: 16, height: 16, shrink: 0, margin: [0, 6, 0, 0] };
const header = tw("flex items-center gap-2 pl-1.5");
const close = tw("p-1.5 rounded-lg hover:bg-close-hover");
const window = tw("p-0.5 rounded-[10px] hover:bg-fill-16");
const focusedWindow = tw("p-0.5 rounded-[10px] bg-fill-16");

export interface CardProps {
  group: () => Group;
  window: number;
  width: () => number;
  focused: () => boolean;
  activated: () => void;
}

export function Card(props: CardProps) {
  const { group, window: id, width } = props;
  const shown = createMemo(() => group().windows.find((candidate) => candidate.id === id)!);
  const icon = createMemo(() => group().app.icon || shown().windowIcon);
  return (
    <view style={() => ({ direction: "column", gap: 4, width: width() })}>
      <view style={header}>
        {() =>
          icon() ? (
            <image style={appIcon} src={() => icon()!} fit="contain" />
          ) : (
            <image style={appIcon} src={symbol("application-x-executable")} fit="contain" tint={palette.ink} />
          )
        }
        <view class="w-0 grow text-[13px] text-ink truncate">{() => shown().title || group().app.name}</view>
        <view style={close} onClick={() => controlToplevel(id, "close")}>
          <image class="size-4" src={symbol("window-close")} fit="contain" tint={palette.ink} />
        </view>
      </view>
      <view
        style={() => (props.focused() ? focusedWindow : window)}
        onClick={() => {
          props.activated();
          controlToplevel(id, "activate");
        }}
      >
        <preview toplevel={id} style={() => ({ width: width() - 4, height: PREVIEW_HEIGHT })} />
      </view>
    </view>
  );
}
