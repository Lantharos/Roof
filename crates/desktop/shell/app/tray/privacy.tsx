import { tw } from "@lantharos/adler";

import { opened } from "../panels/frame/panel.ts";
import { privacy, entries, usesText } from "../panels/privacy/privacy.tsx";
import type { MenuProps } from "../../../../../app/menu/menu.tsx";
import { TrayButton } from "./button.tsx";

const SEEING = "#33d17a";
const HEARING = "#ff9f0a";

const button = tw("group size-7 flex items-center justify-center rounded-lg hover:bg-hover active:bg-pressed");
const openButton = tw("group size-7 flex items-center justify-center rounded-lg bg-pressed");

function seen(): boolean {
  return (entries() ?? []).some((entry) => entry.uses.some((used) => used !== "microphone"));
}

export function Privacy({ side }: Pick<MenuProps, "side">) {
  return () =>
    (entries()?.length ?? 0) > 0 && (
      <TrayButton label={() => usesText((entries() ?? []).flatMap((entry) => entry.uses))} side={side} style={() => (opened(privacy) ? openButton : button)}
        open={() => opened(privacy)} press={privacy.toggle}>
        <view class="group-active:squeeze">
          <view style={() => ({ width: 8, height: 8, radius: 4, background: seen() ? SEEING : HEARING })} />
        </view>
      </TrayButton>
    );
}
