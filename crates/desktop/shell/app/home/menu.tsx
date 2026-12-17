import { createSignal, outputs } from "@lantharos/adler";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { Menu } from "../../../../../app/menu/menu.tsx";
import type { MenuAt } from "../panels/quick/anchor.tsx";

export function desktopMenu(output: number, entries: () => MenuEntry[]) {
  const [menu, show] = createSignal<MenuAt | undefined>(undefined);
  const close = () => show(undefined);
  function open(x: number, y: number) {
    show({ x, y, entries });
  }
  function layer() {
    const at = menu();
    if (!at) return null;
    const screen = outputs().find(screen => screen.id === output);
    if (!screen) return null;
    const x = Math.max(6, Math.min(at.x, screen.width - 6));
    const y = Math.max(6, Math.min(at.y, screen.height - 6));
    const left = x < screen.width / 2;
    const top = y < screen.height / 2;
    return <layer class="relative w-full h-full" place={() => ({
      output, level: "overlay", anchor: ["top", "bottom", "left", "right"],
      width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive",
    })}>
      <view class="absolute inset-0" onClick={close} onMenu={close} />
      <view class="absolute" style={{ inset: [top ? y : null, left ? null : screen.width - x, top ? null : screen.height - y, left ? x : null] }}>
        <Menu entries={at.entries} onClose={close} atPointer inline />
      </view>
    </layer>;
  }
  return { open, layer };
}
