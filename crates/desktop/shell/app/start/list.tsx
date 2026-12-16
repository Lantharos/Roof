import { symbol, tw } from "@lantharos/adler";

import { palette } from "../../../../../app/palette.ts";
import type { Row } from "./apps.ts";
import { entryFile, open } from "./launch.ts";
import { highlighted, scrolled } from "./state.ts";

export const GROUP_HEIGHT = 30;
export const ROW_HEIGHT = 52;
const row = tw("h-[52px] flex items-center gap-3 px-2.5 rounded-xl hover:bg-row active:bg-tile");
const lit = tw("h-[52px] flex items-center gap-3 px-2.5 rounded-xl bg-row hover:bg-row active:bg-tile");

export function visibleRows(rows: Row[], room: number, from: number): Row[] {
  const shown: Row[] = [];
  let used = 0;
  for (const entry of rows.slice(from)) {
    used += entry.kind === "group" ? GROUP_HEIGHT : ROW_HEIGHT;
    if (used > room) break;
    shown.push(entry);
  }
  return shown;
}

export function appRows(rows: Row[]) {
  return rows.flatMap((entry) => (entry.kind === "app" ? [entry.app] : []));
}

export function List(props: { rows: () => Row[]; room: number; pinned: (id: string) => boolean }) {
  return (
    <view class="grow flex-col">
      {() => {
        let appIndex = appRows(props.rows().slice(0, scrolled())).length;
        return visibleRows(props.rows(), props.room, scrolled()).map((entry) => {
          if (entry.kind === "group") {
            return (
              <view class="h-[30px] flex items-end px-2.5 pb-1">
                <view class="text-xs text-quiet">{entry.title}</view>
              </view>
            );
          }
          const index = appIndex++;
          return (
            <view style={() => (highlighted() === index ? lit : row)} onClick={() => open(entry.app)} givesFiles={entryFile(entry.app)}>
              {entry.app.icon ? (
                <image class="size-8" src={entry.app.icon} fit="contain" />
              ) : (
                <image class="size-8" src={symbol("application-x-executable")} fit="contain" tint={palette.ink} />
              )}
              <view class="text-sm font-medium text-ink">{entry.app.name}</view>
              {props.pinned(entry.app.id.replace(/\.desktop$/, "")) && (
                <image class="size-3" src={symbol("view-pin")} fit="contain" tint={palette.quiet} />
              )}
            </view>
          );
        });
      }}
    </view>
  );
}
