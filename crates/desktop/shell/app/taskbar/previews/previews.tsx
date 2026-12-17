import { createEffect, outputs, tw, withScheme, type Style } from "@lantharos/adler";

import { Scroller } from "../../../../../../app/scroller.tsx";
import type { Slot } from "../dock/dock.tsx";
import type { Group } from "../dock/groups.ts";
import { closePanels } from "../../panels/frame/close.ts";
import { layout } from "../frame/screens.ts";
import { Card } from "./card.tsx";
import { cardFocus, closePreviews, previewed, previewState, type PreviewState } from "./state.ts";

const POPUP_GAP = 10;
const MOST_COLUMNS = 4;
const CARD_WIDTH = 204;
const ROW_GAP = 10;
const SLIDE = 8;
const LEAVE_SLIDE = 6;

const SIDES = { bottom: "top", top: "bottom", left: "right", right: "left" } as const;

const frame = tw("flex-col p-2 rounded-[20px] glass bg-glass-deep");

function slide(slot: Slot, distance: number): Style {
  switch (slot.edge) {
    case "bottom":
      return { y: distance };
    case "top":
      return { y: -distance };
    case "left":
      return { x: -distance };
    case "right":
      return { x: distance };
  }
}

export function previewsFor(group: Group, slot: Slot): PreviewState {
  return previewState(group, slot, closePanels);
}

function sizes(group: Group, slot: Slot) {
  const screen = outputs().find((output) => output.id === slot.output) ?? { width: 0, height: 0 };
  const count = group.windows.length;
  const width = Math.min(CARD_WIDTH, Math.floor((screen.width - 40) / Math.min(count, MOST_COLUMNS)) - 12);
  const columns = Math.max(1, Math.floor((screen.width - 24) / (width + 12)));
  const vertical = slot.edge === "left" || slot.edge === "right";
  const room = screen.height - (vertical ? 24 : (layout(slot.output)?.clearance ?? 0) + 36);
  return { width, columns, room };
}

function rowsOf<T>(items: T[], columns: number): T[][] {
  return Array.from({ length: Math.ceil(items.length / columns) }, (_, row) => items.slice(row * columns, (row + 1) * columns));
}

export function Previews(props: { group: Group; slot: Slot; state: PreviewState }) {
  const { group, slot, state } = props;
  const ids = group.windows.map((window) => window.id);
  createEffect(() => {
    if (state.open() && previewed().some((id) => !ids.includes(id))) closePreviews();
  });
  return () => {
    if (!state.open() || ids.length === 0) return null;
    const { width, columns, room } = sizes(group, slot);
    const gap = (slot.metrics.thickness - slot.metrics.button) / 2 + POPUP_GAP;
    const style = () => ({ ...frame, maxHeight: room, ...(state.leaving() ? { opacity: 0, ...slide(slot, LEAVE_SLIDE) } : { starting: { opacity: 0, ...slide(slot, SLIDE) } }) });
    return (
      <popup side={SIDES[slot.edge]} align="center" gap={gap} grab={false}>
        {withScheme(null, () => (
        <view style={style} onHover={state.keep}>
          <Scroller>
            <view style={{ direction: "column", gap: ROW_GAP }}>
              {rowsOf(group.windows, columns).map((row) => (
                <view style={{ direction: "row", gap: ROW_GAP }}>
                  {row.map((window) => (
                    <Card group={group} window={window} width={width} focused={() => previewed()[cardFocus() ?? -1] === window.id} activated={closePreviews} />
                  ))}
                </view>
              ))}
            </view>
          </Scroller>
        </view>
        ))}
      </popup>
    );
  };
}
