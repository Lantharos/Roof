import { t } from "../../../../../../app/i18n/index.ts";
import { createSignal, tw } from "@lantharos/adler";

import { Menu, type MenuProps } from "../../../../../../app/menu/menu.tsx";
import { Glyph } from "../../glyph.tsx";
import type { Slot } from "../../taskbar/dock/dock.tsx";
import { KeyStop } from "../../taskbar/keyboard/stop.tsx";
import { openSettings } from "../quick/state.ts";
import { busy, reopen } from "./state.ts";

const button = tw("group h-10 flex items-center px-1.5 rounded-xl hover:bg-hover active:bg-pressed");

export function PrintIndicator({ side, slot }: Pick<MenuProps, "side"> & { slot: Slot }) {
  const [menu, setMenu] = createSignal(false);
  return () =>
    busy() && (
      <view style={button} onClick={reopen} onMenu={() => setMenu(true)}>
        <KeyStop slot={slot} name="printing" order={() => [2]} activate={reopen} />
        <view class="group-active:squeeze">
          <Glyph name="printer" />
        </view>
        {() => menu() && <Menu side={side} entries={() => [{ label: t("printing-settings"), run: () => openSettings("printers") }]} onClose={() => setMenu(false)} />}
      </view>
    );
}
