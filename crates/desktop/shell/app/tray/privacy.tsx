import { opened } from "../panels/frame/panel.ts";
import { privacy, entries, usesText } from "../panels/privacy/privacy.tsx";
import type { MenuProps } from "../../../../../app/menu/menu.tsx";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { TrayButton, trayStyle } from "./button.tsx";

const SEEING = "#33d17a";
const HEARING = "#ff9f0a";

function seen(): boolean {
  return (entries() ?? []).some((entry) => entry.uses.some((used) => used !== "microphone"));
}

export function Privacy({ side, slot }: Pick<MenuProps, "side"> & { slot: Slot }) {
  return () =>
    (entries()?.length ?? 0) > 0 && (
      <TrayButton label={() => usesText((entries() ?? []).flatMap((entry) => entry.uses))} side={side} style={() => trayStyle(slot, opened(privacy))}
        open={() => opened(privacy)} press={privacy.toggle}>
        <view class="group-active:squeeze">
          <view style={() => ({ width: 8, height: 8, radius: 4, background: seen() ? SEEING : HEARING })} />
        </view>
      </TrayButton>
    );
}
