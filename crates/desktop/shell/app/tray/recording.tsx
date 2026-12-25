import { createSignal, symbol, tw } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Menu, type MenuProps } from "../../../../../app/menu/menu.tsx";
import { recording, stopRecording } from "../overlays/screenshot/state.ts";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { KeyStop } from "../taskbar/keyboard/stop.tsx";
import { Glyph } from "../glyph.tsx";

const RECORD = "#e01b24";
const button = tw("group h-10 flex items-center px-[7px] rounded-xl hover:bg-hover active:bg-pressed");
const openButton = tw("group h-10 flex items-center px-[7px] rounded-xl bg-pressed");

export function Recording({ side, slot }: Pick<MenuProps, "side"> & { slot: Slot }) {
  const [open, setOpen] = createSignal(false);
  const entries = () => [{ label: t("privacy-stop-recording"), icon: { src: symbol("media-record"), symbolic: true }, run: stopRecording }];
  return () =>
    recording() && (
      <view style={() => (open() ? openButton : button)} onClick={() => setOpen(!open())} onMenu={() => setOpen(true)}>
        <KeyStop slot={slot} name="recording" order={() => [3]} activate={() => setOpen(true)} />
        <view class="group-active:squeeze">
          <Glyph name="media-record" size={18} tint={RECORD} />
        </view>
        {() => open() && <Menu side={side} entries={entries} onClose={() => setOpen(false)} />}
      </view>
    );
}
