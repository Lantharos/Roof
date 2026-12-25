import { tw, type Child, type Style, type ViewProps } from "@lantharos/adler";

import { tooltip } from "../../../../../app/focus/tooltip.tsx";
import type { MenuProps } from "../../../../../app/menu/menu.tsx";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { vertical } from "../taskbar/frame/place.ts";

const idle = tw("group flex items-center justify-center hover:bg-hover active:bg-pressed");
const pressed = tw("group flex items-center justify-center bg-pressed");

export function trayStyle({ edge, metrics }: Slot, open: boolean): Style {
  const { button, buttonRadius: radius, trayPadding: side } = metrics;
  const across: Style = vertical(edge) ? { width: button, padding: [side, 0, side, 0] } : { height: button, padding: [0, side, 0, side] };
  return { ...(open ? pressed : idle), ...across, radius };
}

interface TrayButtonProps extends Pick<MenuProps, "side"> {
  label: () => string;
  style: () => Style;
  open?: () => boolean;
  press: () => void;
  menu?: () => void;
  onScroll?: ViewProps["onScroll"];
  children?: Child;
}

export function TrayButton(props: TrayButtonProps) {
  const tip = tooltip(props.label, props.side);
  const then = (run: () => void) => () => {
    tip.hide();
    run();
  };
  return (
    <view style={props.style} accessibility={() => ({ role: "button", label: props.label() })} onHover={tip.hover}
      onClick={then(props.press)} onMenu={props.menu && then(props.menu)} onScroll={props.onScroll}>
      {props.children}
      {() => !props.open?.() && tip.view()}
    </view>
  );
}
