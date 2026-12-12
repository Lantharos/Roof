import { tw } from "@lantharos/adler";

import { Glyph } from "../glyph.tsx";

const shapes = {
  rest: tw("w-full flex-col gap-[3px] p-3.5 rounded-xl bg-fill-7 hover:bg-fill-13 active:bg-fill-19"),
  checked: tw("w-full flex-col gap-[3px] p-3.5 rounded-xl bg-fill-26 hover:bg-fill-32 active:bg-fill-38"),
  lifted: tw("w-full flex-col gap-[3px] p-3.5 rounded-xl bg-lifted"),
  liftedChecked: tw("w-full flex-col gap-[3px] p-3.5 rounded-xl bg-fill-34"),
};
const more = tw("size-8 flex items-center justify-center rounded-lg hover:bg-fill-15");
const chevron = tw("size-3.5 flex rotate-0");
const chevronOpen = tw("size-3.5 flex -rotate-90");

export interface TileProps {
  icon: () => string;
  title: () => string;
  subtitle: () => string;
  checked: () => boolean;
  lifted: () => boolean;
  open: () => boolean;
  hasMenu: boolean;
  press: () => void;
  more: () => void;
}

export function Tile(props: TileProps) {
  return (
    <view style={() => (props.lifted() ? (props.checked() ? shapes.liftedChecked : shapes.lifted) : props.checked() ? shapes.checked : shapes.rest)} onClick={props.press}>
      <view class="h-8 flex items-center justify-between">
        {() => <Glyph name={props.icon()} size={22} />}
        {props.hasMenu && (
          <view style={more} onClick={props.more}>
            <view style={() => (props.open() ? chevronOpen : chevron)}>
              <Glyph name="go-next" size={14} />
            </view>
          </view>
        )}
      </view>
      <view class="text-[13px] font-semibold text-ink truncate">{props.title}</view>
      <view style={() => (props.checked() ? subtitleChecked : subtitle)}>{props.subtitle}</view>
    </view>
  );
}

const subtitle = tw("text-[11px] text-ink-65 truncate");
const subtitleChecked = tw("text-[11px] text-ink-85 truncate");
