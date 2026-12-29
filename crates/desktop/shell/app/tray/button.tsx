import { tw, type Child, type Style, type ViewProps } from "@lantharos/adler";

import { tooltip } from "../../../../../app/focus/tooltip.tsx";
import type { MenuProps } from "../../../../../app/menu/menu.tsx";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { KeyStop } from "../taskbar/keyboard/stop.tsx";
import { vertical } from "../taskbar/frame/place.ts";

const idle = tw("group flex items-center justify-center hover:bg-hover active:bg-pressed");
const pressed = tw("group flex items-center justify-center bg-pressed");
const around = tw("group flex items-center justify-center");
const circle = tw("flex items-center justify-center rounded-full group-hover:bg-hover group-active:bg-pressed");
const pressedCircle = tw("flex items-center justify-center rounded-full bg-pressed");

function trayStyle({ edge, metrics }: Slot, open: boolean): Style {
  const { button, buttonRadius: radius, trayPadding: side } = metrics;
  const across: Style = vertical(edge) ? { width: button, padding: [side, 0, side, 0] } : { height: button, padding: [0, side, 0, side] };
  return { ...(open ? pressed : idle), ...across, radius };
}

function aroundStyle({ edge, metrics }: Slot): Style {
  return { ...around, ...(vertical(edge) ? { width: metrics.button } : { height: metrics.button }) };
}

function circleStyle({ metrics: { trayPadding: side } }: Slot, open: boolean): Style {
  return { ...(open ? pressedCircle : circle), padding: [side, side, side, side] };
}

interface TrayButtonProps extends Pick<MenuProps, "side"> {
  slot: Slot;
  name: string;
  order: number;
  /** Lights up a circle around what it shows instead of the taskbar's whole height, which still takes clicks. */
  round?: boolean;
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
  const contents = () => (
    <>
      <KeyStop slot={props.slot} name={props.name} round={props.round} order={() => [props.order]} activate={press} />
      {props.children}
    </>
  );
  return (
    <view style={() => (props.round ? aroundStyle(props.slot) : trayStyle(props.slot, props.open()))} accessibility={() => ({ role: "button", label: props.label() })} onHover={(inside) => tip.hover(inside && !props.open())}
      onClick={press} onMenu={props.menu && then(props.menu)} onScroll={props.onScroll}>
      {props.round ? <view style={() => circleStyle(props.slot, props.open())}>{contents()}</view> : contents()}
      {tip.view()}
    </view>
  );
}
