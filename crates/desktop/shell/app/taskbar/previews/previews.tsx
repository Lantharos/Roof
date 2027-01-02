import { createEffect, createMemo, tw, untrack, withScheme } from "@lantharos/adler";
import { outputs } from "@lantharos/adler/shell";

import { Scroller } from "../../../../../../app/controls/scroller.tsx";
import type { Slot } from "../dock/dock.tsx";
import type { Group } from "../dock/groups.ts";
import { closePanels } from "../../panels/frame/close.ts";
import { BarEdge } from "../frame/edge.tsx";
import { vertical } from "../frame/place.ts";
import { Card } from "./card.tsx";
import { cardFocus, closePreviews, previewed, previewState, type PreviewState } from "./state.ts";

const POPUP_GAP = 10;
const MOST_COLUMNS = 4;
const CARD_WIDTH = 204;
const ROW_GAP = 10;

const SIDES = { bottom: "top", top: "bottom", left: "right", right: "left" } as const;

const frame = tw("flex-col p-2 rounded-[20px] glass bg-glass-deep");

export function previewsFor(group: () => Group, slot: Slot): PreviewState {
  return previewState(group, slot, closePanels);
}

function sizes(count: number, slot: Slot) {
  const screen = outputs().find((output) => output.id === slot.output) ?? { width: 0, height: 0 };
  const width = Math.min(CARD_WIDTH, Math.floor((screen.width - 40) / Math.min(count, MOST_COLUMNS)) - 12);
  const columns = Math.max(1, Math.floor((screen.width - 24) / (width + 12)));
  const room = screen.height - (vertical(slot.edge) ? 24 : slot.metrics.thickness + slot.metrics.margin + 36);
  return { width, columns, room };
}

function rowsOf<T>(items: T[], columns: number): T[][] {
  return Array.from({ length: Math.ceil(items.length / columns) }, (_, row) => items.slice(row * columns, (row + 1) * columns));
}

export function Previews(props: { group: () => Group; slot: Slot; state: PreviewState }) {
  const { slot, state } = props;
  createEffect(() => {
    const ids = props.group().windows.map((window) => window.id);
    if (state.open() && previewed().some((id) => !ids.includes(id))) closePreviews();
  });
  const open = createMemo(state.open);
  const count = createMemo(() => props.group().windows.length);
  return () => {
    if (!open() || count() === 0) return null;
    const ids = untrack(props.group).windows.map((window) => window.id);
    const size = createMemo(() => sizes(ids.length, slot));
    const columns = createMemo(() => size().columns);
    return (
      <BarEdge slot={slot}>
        <popup side={SIDES[slot.edge]} align="center" gap={POPUP_GAP} grab={false} fluid={() => !state.leaving()}>
          {withScheme(null, () => (
            <view style={() => ({ ...frame, maxHeight: size().room })} onHover={state.keep}>
              <Scroller>
                <view style={{ direction: "column", gap: ROW_GAP }}>
                  {() => rowsOf(ids, columns()).map((row) => (
                    <view style={{ direction: "row", gap: ROW_GAP }}>
                      {row.map((id) => (
                        <Card group={props.group} window={id} width={() => size().width} focused={() => previewed()[cardFocus() ?? -1] === id} activated={closePreviews} />
                      ))}
                    </view>
                  ))}
                </view>
              </Scroller>
            </view>
          ))}
        </popup>
      </BarEdge>
    );
  };
}
