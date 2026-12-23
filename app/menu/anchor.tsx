import { createSignal, type Style } from "@lantharos/adler";

import { Menu, type MenuProps } from "./menu.tsx";
import type { MenuEntry } from "./entries.ts";

interface EdgeAnchor {
  side?: MenuProps["side"];
  outset?: number;
}

export interface MenuAt extends EdgeAnchor {
  x: number;
  y: number;
  entries: () => MenuEntry[];
}

function position({ x, y, side, outset = 0 }: MenuAt): Style["inset"] {
  switch (side) {
    case "top": return [-outset, null, null, x];
    case "bottom": return [null, null, -outset, x];
    case "left": return [y, null, null, -outset];
    case "right": return [y, -outset, null, null];
    default: return [y, null, null, x];
  }
}

export function MenuAnchor(props: { at: MenuAt; close: () => void }) {
  const style: Style = { position: "absolute", inset: position(props.at), width: 1, height: 1 };
  return (
    <view style={style}>
      <Menu atPointer side={props.at.side} entries={props.at.entries} onClose={props.close} />
    </view>
  );
}

export function contextMenu(entries: () => MenuEntry[], edge?: EdgeAnchor, prepare?: () => void) {
  const [at, set] = createSignal<MenuAt | null>(null);
  return {
    show(x: number, y: number) {
      if (!entries().length) return;
      prepare?.();
      set({ x, y, entries, ...edge });
    },
    view() {
      const position = at();
      return position && <MenuAnchor at={position} close={() => set(null)} />;
    },
  };
}
