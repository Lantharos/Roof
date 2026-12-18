import { controlToplevel, createMemo, createSignal, For, toplevels, tw, type Style, type Toplevel, type ToplevelAction } from "@lantharos/adler";

import { Menu } from "../../../../../app/menu/menu.tsx";
import { glyphs } from "../../../../../app/window-glyphs.ts";
import { windowMenu } from "./menu.ts";

const BUTTONS = ["minimize", "maximize", "close"] as const satisfies readonly ToplevelAction[];

const bar = {
  activated: tw("w-full h-full flex items-center gap-1 px-1.5 bg-bar text-bar-ink"),
  backdrop: tw("w-full h-full flex items-center gap-1 px-1.5 bg-bar text-bar-quiet"),
};
const button = tw("group size-7 items-center justify-center rounded-full hover:bg-bar-hover active:scale-96");
const glyph = {
  activated: tw("size-4 tint-bar-quiet group-hover:tint-bar-ink"),
  backdrop: tw("size-4 tint-bar-faint group-hover:tint-bar-ink"),
};

function Button(props: { window: () => Toplevel; action: (typeof BUTTONS)[number] }) {
  return (
    <view style={button} onClick={() => controlToplevel(props.window().id, props.action)}>
      <image
        style={() => (props.window().activated ? glyph.activated : glyph.backdrop)}
        src={glyphs[props.action]}
        fit="contain"
      />
    </view>
  );
}

function MenuAnchor(props: { window: () => Toplevel; at: [number, number]; onClose: () => void }) {
  const [x, y] = props.at;
  const style: Style = { position: "absolute", inset: [y, null, null, x], width: 1, height: 1 };
  return (
    <view style={style}>
      <Menu atPointer entries={() => windowMenu(props.window())} onClose={props.onClose} />
    </view>
  );
}

function Bar(props: { window: () => Toplevel }) {
  return (
    <>
      <view class="w-0 grow mx-2.5 text-[13px] font-semibold truncate">{() => props.window().title}</view>
      {BUTTONS.map((action) => (
        <Button window={props.window} action={action} />
      ))}
    </>
  );
}

function Titlebar(props: { window: () => Toplevel }) {
  const [menuAt, setMenuAt] = createSignal<[number, number] | null>(null);
  const decorated = createMemo(() => props.window().decorated);
  return (
    <decoration class="w-full h-full" toplevel={props.window().id} onMenu={(x, y) => setMenuAt([x, y])}>
      <view style={() => (props.window().activated ? bar.activated : bar.backdrop)}>
        {() => decorated() && <Bar window={props.window} />}
        {() => {
          const at = menuAt();
          return at && <MenuAnchor window={props.window} at={at} onClose={() => setMenuAt(null)} />;
        }}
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
