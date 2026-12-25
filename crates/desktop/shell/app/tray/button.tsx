import { type Child, type Style, type ViewProps } from "@lantharos/adler";

import { tooltip } from "../../../../../app/focus/tooltip.tsx";
import type { MenuProps } from "../../../../../app/menu/menu.tsx";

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
