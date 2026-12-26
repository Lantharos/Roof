import { t } from "../../../../../../app/i18n/index.ts";
import { createSignal } from "@lantharos/adler";

import { Menu, type MenuProps } from "../../../../../../app/menu/menu.tsx";
import { Glyph } from "../../glyph.tsx";
import type { Slot } from "../../taskbar/dock/dock.tsx";
import { TrayButton, trayStyle } from "../../tray/button.tsx";
import { openSettings } from "../quick/state.ts";
import { busy, reopen } from "./state.ts";

export function PrintIndicator({ side, slot }: Pick<MenuProps, "side"> & { slot: Slot }) {
  const [menu, setMenu] = createSignal(false);
  return () =>
    busy() && (
      <TrayButton label={() => t("printing-printing")} side={side} style={() => trayStyle(slot, menu())} open={menu} press={reopen} menu={() => setMenu(true)}>
        <view class="group-active:squeeze">
          <Glyph name="printer" />
        </view>
        {() => menu() && <Menu side={side} entries={() => [{ label: t("printing-settings"), run: () => openSettings("printers") }]} onClose={() => setMenu(false)} />}
      </TrayButton>
    );
}
