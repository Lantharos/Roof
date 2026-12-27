import { createMemo, createSignal, For, symbol, tw } from "@lantharos/adler";

import { revealOffset, scrollFade } from "../../../../../app/controls/scroller.tsx";
import { palette } from "../../../../../app/look/palette.ts";
import type { Row } from "./apps.ts";
import { entryFile, open } from "./launch.ts";
import { listing, paletteGrid, paletteMode } from "./palette/model.ts";
import { appEntries, context } from "./pins/menu.tsx";
import { highlighted, query, scrolled, setHighlighted, setScrolled, showingAll, startShown } from "./state.ts";

const FADE = 32;
const GROUP_HEIGHT = 26;
const ROW_HEIGHT = 48;
const row = tw("h-12 flex items-center gap-3 px-2.5 rounded-xl hover:bg-row active:bg-tile");
const lit = tw("h-12 flex items-center gap-3 px-2.5 rounded-xl bg-row hover:bg-row active:bg-tile");

const [height, measure] = createSignal(0);
const layout = createMemo(() => {
  let total = 0;
  const positions: number[] = [];
  const shown = startShown() && (paletteMode() ? !paletteGrid() : query() || showingAll());
  const rows = (shown ? listing() : []).map(entry => {
    const top = total;
    const index = positions.length;
    if (entry.kind !== "group") positions.push(top);
    total += entry.kind === "group" ? GROUP_HEIGHT : ROW_HEIGHT;
    return { entry, top, bottom: total, index };
  });
  return { rows, positions, total };
});

const limit = () => Math.max(0, layout().total - height());
const offset = () => Math.min(scrolled(), limit());

export function scrollList(delta: number) {
  setScrolled(Math.max(0, Math.min(limit(), offset() + delta * ROW_HEIGHT / 10)));
}

export function revealRow(index: number) {
  const top = layout().positions[index]!;
  const y = revealOffset(offset(), height(), top, top + ROW_HEIGHT, FADE);
  setScrolled(Math.max(0, Math.min(limit(), y)));
}

export function appRows(rows: Row[]) {
  return rows.filter((entry) => entry.kind !== "group");
}

function visible() {
  const { rows } = layout();
  const y = offset();
  let first = 0;
  let last = rows.length;
  while (first < last) {
    const mid = (first + last) >>> 1;
    if (rows[mid]!.bottom <= y) first = mid + 1;
    else last = mid;
  }
  const end = y + height();
  while (last < rows.length && rows[last]!.top < end) last++;
  return rows.slice(first, last);
}

export function List(props: { pinned: (id: string) => boolean }) {
  return (
    <view class="relative grow min-h-0 min-w-0 overflow-hidden" onLayout={(_, height) => measure(height)}
      style={() => ({ scrollFade: scrollFade(offset(), limit() - offset(), FADE) })}>
      <For each={visible} by={row => row}>
        {item => (
          <view class="absolute left-0 right-0 flex-col" style={() => ({ inset: [item().top - offset(), 0, null, 0] })}>
            {renderRow(item().entry, item().index, props.pinned)}
          </view>
        )}
      </For>
    </view>
  );
}

function renderRow(entry: Row, index: number, pinned: (id: string) => boolean) {
  if (entry.kind === "group") {
    return (
      <view class="h-[26px] flex items-end px-2.5 pb-1">
        <view class="text-xs text-quiet">{entry.title}</view>
      </view>
    );
  }
  if (entry.kind === "result") {
    const { icon, title, description, activate, preview } = entry.item;
    const menu = entry.item.menu && context(index, entry.item.menu);
    return (
      <view style={() => highlighted() === index ? lit : row} onClick={activate} onMenu={menu?.show} onMove={() => setHighlighted(index)}>
        {menu?.view}
        {preview && preview !== "answer" && "glyph" in preview ? <view class="w-8 text-2xl text-center text-ink">{preview.glyph}</view> :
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
      {() => pinned(entry.app.id.replace(/\.desktop$/, "")) && (
        <image class="size-3" src={symbol("view-pin")} fit="contain" tint={palette.quiet} />
      )}
    </view>
  );
}
