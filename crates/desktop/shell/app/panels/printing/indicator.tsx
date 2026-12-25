import { t } from "../../../../../../app/i18n/index.ts";
import { createSignal, tw } from "@lantharos/adler";

import { Menu, type MenuProps } from "../../../../../../app/menu/menu.tsx";
import { Glyph } from "../../glyph.tsx";
import { TrayButton } from "../../tray/button.tsx";
import { openSettings } from "../quick/state.ts";
import { busy, reopen } from "./state.ts";

const button = tw("group h-10 flex items-center px-1.5 rounded-xl hover:bg-hover active:bg-pressed");

export function PrintIndicator({ side }: Pick<MenuProps, "side">) {
  const [menu, setMenu] = createSignal(false);
  return () =>
    busy() && (
      <TrayButton label={() => t("printing-printing")} side={side} style={() => button} open={menu} press={reopen} menu={() => setMenu(true)}>
        <view class="group-active:squeeze">
          <Glyph name="printer" />
        </view>
        {() => menu() && <Menu side={side} entries={() => [{ label: t("printing-settings"), run: () => openSettings("printers") }]} onClose={() => setMenu(false)} />}
      </TrayButton>
    );
}
