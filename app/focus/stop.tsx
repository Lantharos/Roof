import { createSignal, tw, type AdlerNode, type Child, type Drag, type Style, type ViewProps } from "@lantharos/adler";

import { palette } from "../palette.ts";
import { addStop, leaveFocus, type Stop as Handlers } from "./focus.ts";

type Text = string | (() => string);

const ring = tw("absolute inset-0 border-2 border-ink-80");

export interface StopProps extends Omit<Handlers, "light" | "type"> {
  style: Style | (() => Style);
  role?: "button" | "switch" | "menuitem" | "slider";
  label?: Text;
  checked?: () => boolean;
  drag?: Drag;
  hover?: (inside: boolean) => void;
  children?: Child;
}

const read = <T,>(value: T | (() => T)) => (typeof value === "function" ? (value as () => T)() : value);

export function Stop(props: StopProps): Child {
  const { press, step, menu, remove } = props;
  const [lit, light] = createSignal(false);
  const click = press && (() => {
    leaveFocus();
    press();
  });
  const accessibility: ViewProps["accessibility"] = () => ({
    role: props.role ?? "button",
    label: props.label && read(props.label),
    checked: props.checked?.(),
  });
  const node = (
    <view placed style={props.style} accessibility={accessibility} onClick={click} onMenu={menu} onDrag={props.drag} onHover={props.hover}>
      {props.children}
      {() => lit() && <view style={() => ({ ...ring, radius: read(props.style).radius })} />}
    </view>
  );
  addStop(node as AdlerNode, { light, press, step, menu, remove });
  return node;
}
