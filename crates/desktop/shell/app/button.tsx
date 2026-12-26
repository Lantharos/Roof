import type { Child, Color, PopupProps, Style } from "@lantharos/adler";

import { Stop } from "../../../../app/focus/stop.tsx";
import { tooltip } from "../../../../app/focus/tooltip.tsx";
import { Glyph } from "./glyph.tsx";

export interface IconButtonProps {
  icon: string | (() => string);
  label: string | (() => string);
  run: () => void;
  style: Style | (() => Style);
  size?: number;
  tint?: () => Color | undefined;
  checked?: () => boolean;
  menu?: (x: number, y: number) => void;
  remove?: () => void;
  side?: PopupProps["side"];
  children?: Child;
}

export function IconButton(props: IconButtonProps) {
  const label = () => (typeof props.label === "function" ? props.label() : props.label);
  const tip = tooltip(label, props.side);
  const press = () => {
    tip.hide();
    props.run();
  };
  return (
    <Stop style={props.style} label={label} checked={props.checked} press={press} menu={props.menu} remove={props.remove} hover={tip.hover}>
      {props.children ?? (() => <Glyph name={typeof props.icon === "function" ? props.icon() : props.icon} size={props.size} tint={props.tint?.()} />)}
      {tip.view}
    </Stop>
  );
}
