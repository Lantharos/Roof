import type { Style } from "@lantharos/adler";

import { Menu } from "../../../../../../app/menu/menu.tsx";
import type { MenuEntry } from "../../../../../../app/menu/entries.ts";

export interface MenuAt {
  x: number;
  y: number;
  entries: () => MenuEntry[];
}

export function MenuAnchor(props: { at: MenuAt; close: () => void }) {
  const style: Style = { position: "absolute", inset: [props.at.y, null, null, props.at.x], width: 1, height: 1 };
  return (
    <view style={style}>
      <Menu atPointer entries={props.at.entries} onClose={props.close} />
    </view>
  );
}
