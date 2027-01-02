import { controlToplevel, createMemo, For, symbol, toplevels, tw, type Toplevel, type ToplevelAction } from "@lantharos/adler";

import { contextMenu } from "../../../../../app/menu/anchor.tsx";
import { desktop } from "../feeds.ts";
import { windowMenu } from "./menu.ts";

const BUTTONS = ["minimize", "maximize", "close"] as const satisfies readonly ToplevelAction[];

const bar = {
  activated: tw("w-full h-full flex items-center px-1.5 text-bar-ink"),
  backdrop: tw("w-full h-full flex items-center px-1.5 text-bar-faint"),
};
const glyph = tw("size-4 tint-bar-quiet group-hover:tint-bar-ink");
const closeGlyph = tw("size-4 tint-bar-quiet group-hover:tint-bar-close-ink");
const plate = tw("size-5 items-center justify-center bg-bar-button group-hover:bg-bar-hover");
const closePlate = tw("size-5 items-center justify-center bg-bar-button group-hover:bg-bar-close");
const plateRadius = createMemo(() => (desktop()?.taskbar.roundedCorners === false ? 0 : 10));

function Button(props: { window: () => Toplevel; action: (typeof BUTTONS)[number] }) {
  const closing = props.action === "close";
  const restores = () => props.action === "maximize" && props.window().maximized;
  return (
    <view class="group w-7 h-full items-center justify-center" onClick={() => controlToplevel(props.window().id, restores() ? "unmaximize" : props.action)}>
      <view style={() => ({ ...(closing ? closePlate : plate), radius: plateRadius() })}>
        <image
          style={closing ? closeGlyph : glyph}
          src={() => symbol(`window-${restores() ? "restore" : props.action}`)}
          fit="contain"
        />
      </view>
    </view>
  );
}

function Bar(props: { window: () => Toplevel }) {
  return (
    <>
      <view class="w-0 grow mx-2.5 text-[13px] font-medium truncate">{() => props.window().title}</view>
      {BUTTONS.map((action) => (
        <Button window={props.window} action={action} />
      ))}
    </>
  );
}

function Titlebar(props: { window: () => Toplevel }) {
  const menu = contextMenu(() => windowMenu(props.window()));
  const decorated = createMemo(() => props.window().decorated);
  return (
    <decoration class="w-full h-full" toplevel={props.window().id} onMenu={menu.show}>
      <view style={() => (props.window().activated ? bar.activated : bar.backdrop)}>
        {() => decorated() && <Bar window={props.window} />}
        {menu.view}
      </view>
    </decoration>
  );
}

export function Titlebars() {
  return (
    <For each={toplevels} by={(window) => window.id}>
      {(window) => <Titlebar window={window} />}
    </For>
  );
}
