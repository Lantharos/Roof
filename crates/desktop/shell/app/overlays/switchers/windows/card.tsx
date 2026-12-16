import { controlToplevel, symbol, tw, type Accessor, type Toplevel } from "@lantharos/adler";

import { glyphs } from "../../../../../../../app/window-glyphs.ts";

export interface Size {
  width: number;
  height: number;
}

const item = tw("p-2.5 flex-col gap-2 rounded-xl");
const chosen = tw("p-2.5 flex-col gap-2 rounded-xl bg-fill-18");
const close = tw("size-6 items-center justify-center rounded-md hover:bg-close-hover");
const hiddenClose = tw("size-6 opacity-0");

const ownIcon = (window: Toplevel) => window.icon || window.windowIcon;

export function Card(props: {
  window: Accessor<Toplevel>;
  size: Accessor<Size>;
  selected: Accessor<boolean>;
  onClick: () => void;
  onHover: () => void;
}) {
  return (
    <view style={() => (props.selected() ? chosen : item)} onClick={props.onClick} onHover={(entered) => entered && props.onHover()}>
      <view class="h-6 px-0.5 flex items-center gap-2" style={() => ({ width: props.size().width })}>
        {() =>
          ownIcon(props.window()) ? (
            <image class="size-4" src={ownIcon(props.window())} fit="contain" />
          ) : (
            <image class="size-4 tint-ink" src={symbol("application-x-executable")} fit="contain" />
          )
        }
        <view class="w-0 grow text-[13px] font-medium text-ink truncate">{() => props.window().title || props.window().name}</view>
        {() =>
          props.selected() ? (
            <view style={close} onClick={() => controlToplevel(props.window().id, "close")}>
              <image class="size-4 tint-ink" src={glyphs.close} fit="contain" />
            </view>
          ) : (
            <view style={hiddenClose} />
          )
        }
      </view>
      <preview toplevel={props.window().id} style={() => ({ width: props.size().width, height: props.size().height })} />
    </view>
  );
}
