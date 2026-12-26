import { createSignal, symbol } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Menu, type MenuProps } from "../../../../../app/menu/menu.tsx";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { recording, stopRecording } from "../overlays/screenshot/state.ts";
import { Glyph } from "../glyph.tsx";
import { TrayButton, trayStyle } from "./button.tsx";

const RECORD = "#e01b24";

export function Recording({ side, slot }: Pick<MenuProps, "side"> & { slot: Slot }) {
  const [open, setOpen] = createSignal(false);
  const entries = () => [{ label: t("privacy-stop-recording"), icon: { src: symbol("media-record"), symbolic: true }, run: stopRecording }];
  return () =>
    recording() && (
      <TrayButton label={() => t("tray-recording")} side={side} style={() => trayStyle(slot, open())} open={open}
        press={() => setOpen(!open())} menu={() => setOpen(true)}>
        <view class="group-active:squeeze">
          <Glyph name="media-record" size={18} tint={RECORD} />
        </view>
        {() => open() && <Menu side={side} entries={entries} onClose={() => setOpen(false)} />}
      </TrayButton>
    );
}
