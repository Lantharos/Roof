import { tw, type Child, type Style, type ViewProps } from "@lantharos/adler";

import { tooltip } from "../../../../../app/focus/tooltip.tsx";
import type { MenuProps } from "../../../../../app/menu/menu.tsx";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { KeyStop } from "../taskbar/keyboard/stop.tsx";
import { vertical } from "../taskbar/frame/place.ts";

const idle = tw("group flex items-center justify-center hover:bg-hover active:bg-pressed");
const pressed = tw("group flex items-center justify-center bg-pressed");

function trayStyle({ edge, metrics }: Slot, open: boolean): Style {
  const { button, buttonRadius: radius, trayPadding: side } = metrics;
  const across: Style = vertical(edge) ? { width: button, padding: [side, 0, side, 0] } : { height: button, padding: [0, side, 0, side] };
  return { ...(open ? pressed : idle), ...across, radius };
}

interface TrayButtonProps extends Pick<MenuProps, "side"> {
  slot: Slot;
  name: string;
  order: number;
  label: () => string;
  open: () => boolean;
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
  const press = then(props.press);
  return (
    <view style={() => trayStyle(props.slot, props.open())} accessibility={() => ({ role: "button", label: props.label() })} onHover={(inside) => tip.hover(inside && !props.open())}
      onClick={press} onMenu={props.menu && then(props.menu)} onScroll={props.onScroll}>
      <KeyStop slot={props.slot} name={props.name} order={() => [props.order]} activate={press} />
      {props.children}
      {tip.view()}
    </view>
  );
}
