import type { Child, Style } from "@lantharos/adler";

import { Menu, type MenuProps } from "../../../../../../app/menu/menu.tsx";
import type { Slot } from "../dock/dock.tsx";
import { vertical } from "./place.ts";

export function BarEdge(props: { slot: Slot; children: Child }) {
  const { edge, metrics } = props.slot;
  const outset = (metrics.button - metrics.thickness) / 2;
  const style: Style = { position: "absolute", inset: vertical(edge) ? [0, outset, 0, outset] : [outset, 0, outset, 0] };
  return <view style={style}>{props.children}</view>;
}

export function BarMenu({ slot, ...menu }: MenuProps & { slot: Slot }) {
  return (
    <BarEdge slot={slot}>
      <Menu {...menu} />
    </BarEdge>
  );
}
