import { createSignal } from "@lantharos/adler";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { Menu } from "../../../../../app/menu/menu.tsx";

export function desktopMenu(output: number, entries: () => MenuEntry[]) {
  const [menu, show] = createSignal<[number, number] | undefined>(undefined);
  const close = () => show(undefined);
  function open(x: number, y: number) {
    show([x, y]);
  }
  function layer() {
    const at = menu();
    if (!at) return null;
    const [x, y] = at;
    return <layer class="w-full h-full" place={() => ({
      output, level: "overlay", anchor: ["top", "left"], margin: [Math.floor(y), 0, 0, Math.floor(x)],
      width: 1, height: 1, exclusiveZone: -1, input: false,
    })}>
      <Menu atPointer entries={entries} onClose={close} />
    </layer>;
  }
  return { open, layer };
}
