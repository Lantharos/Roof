import { controlToplevel, For, toplevels, tw, type Toplevel, type ToplevelAction } from "@lantharos/adler";

import { palette } from "../../../../app/palette.ts";
import { glyphs } from "./glyphs.ts";

const BUTTONS = ["minimize", "maximize", "close"] as const satisfies readonly ToplevelAction[];

const bar = {
  activated: tw("w-full h-full flex items-center gap-1 px-1.5 bg-bar text-bar-ink"),
  backdrop: tw("w-full h-full flex items-center gap-1 px-1.5 bg-bar text-bar-quiet"),
};
const button = tw("size-7 items-center justify-center rounded-full hover:bg-bar-hover active:scale-96");

function Button(props: { window: () => Toplevel; action: (typeof BUTTONS)[number] }) {
  return (
    <view style={button} onClick={() => controlToplevel(props.window().id, props.action)}>
      {() =>
        props.window().activated ? (
          <image class="size-4" src={glyphs[props.action]} fit="contain" tint={palette["bar-quiet"]} />
        ) : (
          <image class="size-4" src={glyphs[props.action]} fit="contain" tint={palette["bar-faint"]} />
        )
      }
    </view>
  );
}

function Titlebar(props: { window: () => Toplevel }) {
  return (
    <decoration class="w-full h-full" toplevel={props.window().id}>
      <view style={() => (props.window().activated ? bar.activated : bar.backdrop)}>
        <view class="w-0 grow mx-2.5 text-[13px] font-semibold truncate">{() => props.window().title}</view>
        {BUTTONS.map((action) => (
          <Button window={props.window} action={action} />
        ))}
      </view>
    </decoration>
  );
}

export function Titlebars() {
  return (
    <For each={() => toplevels().filter((window) => window.decorated)} by={(window) => window.id}>
      {(window) => <Titlebar window={window} />}
    </For>
  );
}
