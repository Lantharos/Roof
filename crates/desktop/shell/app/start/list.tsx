import { symbol, tw } from "@lantharos/adler";

import { palette } from "../../../../../app/palette.ts";
import type { Row } from "./apps.ts";
import { entryFile, open } from "./launch.ts";
import { appEntries, context } from "./pins/menu.tsx";
import { highlighted, scrolled, setHighlighted } from "./state.ts";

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

export function lastRow(rows: Row[], room: number) {
  let from = rows.length;
  while (from > 0) {
    room -= rows[from - 1]!.kind === "group" ? GROUP_HEIGHT : ROW_HEIGHT;
    if (room < 0) break;
    from--;
  }
  return from;
}

export function appRows(rows: Row[]) {
  return rows.filter((entry) => entry.kind !== "group");
}

export function List(props: { rows: () => Row[]; room: number; pinned: (id: string) => boolean }) {
  return (
    <view class="grow min-w-0 flex-col">
      {() => {
        const from = Math.min(scrolled(), lastRow(props.rows(), props.room));
        let appIndex = appRows(props.rows().slice(0, from)).length;
        return visibleRows(props.rows(), props.room, from).map((entry) => {
          if (entry.kind === "group") {
            return (
              <view class="h-[30px] flex items-end px-2.5 pb-1">
                <view class="text-xs text-quiet">{entry.title}</view>
              </view>
            );
          }
          const index = appIndex++;
          if (entry.kind === "result") {
            const { icon, title, description, activate, preview } = entry.item;
            const menu = entry.item.menu && context(index, entry.item.menu);
            return (
              <view style={() => highlighted() === index ? lit : row} onClick={activate} onMenu={menu?.show} onMove={() => setHighlighted(index)}>
                {menu?.view}
                {preview && preview !== "answer" && "glyph" in preview ? <view class="text-2xl w-8">{preview.glyph}</view> :
                <image class="size-8" src={icon.src} fit="contain" tint={icon.symbolic ? palette.ink : undefined} />}
                <view class="grow min-w-0 flex-col">
                  <view class="text-sm font-medium text-ink truncate">{title}</view>
                  {description && <view class="text-xs text-quiet truncate">{description}</view>}
                </view>
              </view>
            );
          }
          const menu = context(index, () => appEntries(entry.app));
          return (
            <view onMenu={menu.show} onMove={() => setHighlighted(index)} style={() => (highlighted() === index ? lit : row)} onClick={() => open(entry.app)} givesFiles={entryFile(entry.app)}>
              {menu.view}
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
