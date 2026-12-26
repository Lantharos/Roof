import { motion, tw } from "@lantharos/adler";

import { accent } from "../../../../../../app/look/accent.ts";
import { Stop } from "../../../../../../app/focus/stop.tsx";
import { t } from "../../../../../../app/i18n/index.ts";
import { IconButton } from "../../button.tsx";
import { Glyph } from "../../glyph.tsx";

const shapes = {
  rest: tw("w-full flex-col gap-[3px] p-3.5 rounded-xl lens bg-fill-7 hover:bg-fill-13 active:bg-fill-19"),
  checked: {
    ...tw("w-full flex-col gap-[3px] p-3.5 rounded-xl lens"),
    background: accent.tile,
    hover: { background: accent.tileHover },
    pressed: { background: accent.tilePressed },
  },
  lifted: tw("w-full flex-col gap-[3px] p-3.5 rounded-xl lens bg-lifted"),
  liftedChecked: { ...tw("w-full flex-col gap-[3px] p-3.5 rounded-xl lens"), background: accent.tileHover },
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
  hasMenu: () => boolean;
  press: () => void;
  more: () => void;
  menu: (x: number, y: number) => void;
}

export function Tile(props: TileProps) {
  const surface = () => {
    if (props.lifted()) return props.checked() ? shapes.liftedChecked : shapes.lifted;
    const style = props.checked() ? shapes.checked : shapes.rest;
    return motion() === "full" ? { ...style, pressed: { ...style.pressed, squeeze: true } } : style;
  };
  return (
    <Stop role="switch" style={surface} label={() => `${props.title()}, ${props.subtitle()}`} checked={props.checked} press={props.press} menu={props.menu}>
      <view class="h-8 flex items-center justify-between">
        {() => <Glyph name={props.icon()} size={22} tint={props.checked() ? accent.onTile : undefined} />}
        {() => props.hasMenu() && (
          <IconButton icon="go-next" label={t("quick-settings-show-options")} style={more} run={props.more}>
            <view style={() => (props.open() ? chevronOpen : chevron)}>
              {() => <Glyph name="go-next" size={14} tint={props.checked() ? accent.onTile : undefined} />}
            </view>
          </IconButton>
        )}
      </view>
      <view style={() => (props.checked() ? titleChecked : title)}>{props.title}</view>
      <view style={() => (props.checked() ? subtitleChecked : subtitle)}>{props.subtitle}</view>
    </Stop>
  );
}

const title = tw("text-[13px] font-semibold text-ink truncate");
const titleChecked = { ...title, color: accent.onTile };
const subtitle = tw("text-[11px] text-ink-65 truncate");
const subtitleChecked = { ...subtitle, color: accent.onTileQuiet };
