import { createEffect, createMemo, createSignal, For, tw, untrack } from "@lantharos/adler";
import { textCursor } from "../../../../../app/controls/text-input.tsx";

import { t } from "../../../../../app/i18n/index.ts";
import { revealOffset, scrollFade } from "../../../../../app/controls/scroller.tsx";
import { palette } from "../../../../../app/look/palette.ts";
import { pointing } from "../../../../../app/input/pointing.ts";
import { wheelSteps } from "../../../../../app/input/wheel.ts";
import { Glyph } from "../glyph.tsx";
import { writeSetting } from "../panels/quick/state.ts";
import { textLine } from "../text/line.ts";
import { lineView } from "../text/view.tsx";
import { describe, SKIN_TONES, withTone, type Item, type Tab } from "./catalog/catalog.ts";
import { copyEmoji, emojis, insertEmoji, recent, tone, tones } from "./index.ts";
import { close, type Panel } from "./pickers.tsx";

import { GridLayout, CELL_SIZE as CELL } from "./layout.ts";

type Zone = "grid" | "tone" | "tabs" | "tones";
const zones: Zone[] = ["grid", "tone", "tabs"];
const TABS = 9;
const PADDING = 12;
const ICON = 16;
const GAP = 10;
const cell = tw("justify-center items-center rounded-[10px] text-ink");
const chosen = tw("justify-center items-center rounded-[10px] bg-fill-20 text-ink");
const picture = tw("font-emoji text-[29px] text-ink");
const character = tw("text-[23px] text-ink");
const label = tw("text-sm text-ink truncate");

function remembered(text: string): Item {
  const base = text.replace(/[🏻-🏿]/gu, "");
  const item = emojis()?.items.find(base);
  return { text, face: text, toned: null, kind: item?.kind ?? "emoji", name: item?.name ?? text, order: -1, keywords: "", aliases: [] };
}

interface Browser {
  catalog: Tab[];
  recent: string;
  tabs: Tab[];
  layout: GridLayout;
}

let browser: Browser | undefined;
function browse(): Browser {
  const catalog = emojis()?.items.tabs ?? [];
  const entries = recent();
  const key = JSON.stringify(entries);
  if (browser && browser.catalog === catalog && browser.recent === key) return browser;
  const tabs = entries.length
    ? [{ id: "recent", title: t("emoji-recently-used"), icon: "document-open-recent", sections: [] }, ...catalog]
    : catalog;
  const layout = new GridLayout(tabs.flatMap((section) => section.id === "recent"
    ? [{ title: section.title, tab: section, items: entries.map(remembered) }]
    : GridLayout.sections(section.sections)));
  browser = { catalog, recent: key, tabs, layout };
  return browser;
}

export function Emoji(): Panel {
  const line = textLine({ changed: reset });
  const query = line.text;
  const { view: search, placing } = lineView({ line, fontSize: 14, focused: () => true, placeholder: () => t("emoji-search") });
  const [zone, focus] = createSignal<Zone>("grid");
  const [focusedTab, highlightTab] = createSignal(0);
  const [focusedTone, highlightTone] = createSignal(0);
  const [firstTab, start] = createSignal(0);
  const [choice, choose] = createSignal(0);
  const [offset, scroll] = createSignal(0);
  const [room, measure] = createSignal(272);
  const pointer = pointing();
  const groups = createMemo(browse);
  const tabs = () => groups().tabs;
  const layout = createMemo(() => query()
    ? new GridLayout([{ title: null, tab: null, items: emojis()?.index.search(query()) ?? [] }])
    : groups().layout);
  const length = () => layout().height;
  const clamp = (value: number) => Math.max(0, Math.min(value, length() - room()));
  const visible = createMemo(() => {
    const grid = layout();
    const [start, end] = grid.rowRange(offset(), offset() + room());
    return grid.rows.slice(start, end);
  });
  const selected = () => visible()[0]?.tab;
  const current = () => layout().cells[choice()]?.item;
  const toneOpen = () => zone() === "tones";
  const scrollTabs = wheelSteps((steps) => start(Math.max(0, Math.min(tabs().length - TABS, firstTab() + steps))));
  const showTab = (index: number) => {
    if (index < firstTab()) start(index);
    else if (index >= firstTab() + TABS) start(index - TABS + 1);
  };
  const atTab = createMemo(() => Math.max(0, tabs().findIndex((tab) => tab === selected())));
  createEffect(() => {
    const index = atTab();
    untrack(() => showTab(index));
  });
  function use(item: Item, copy = false) {
    const text = withTone(item, tone());
    close();
    if (copy) copyEmoji(text);
    else insertEmoji(text);
  }
  function reset() {
    choose(0);
    scroll(0);
    focus("grid");
  }
  function change(index: number) {
    const tab = tabs()[index];
    if (!tab) return;
    line.set("");
    const grid = groups().layout;
    const row = grid.tabRows.get(tab) ?? 0;
    const top = grid.rows[row]?.y ?? 0;
    scroll(Math.min(top, Math.max(0, grid.height - room())));
    choose(grid.rows[row + 1]?.cells[0]?.index ?? 0);
    focus("grid");
  }
  function move(horizontal: number, vertical: number) {
    const grid = layout();
    const target = grid.cells[choice()];
    if (!target) return;
    const next = vertical ? grid.neighbour(target, vertical) : grid.cells[choice() + horizontal];
    if (!next) {
      if (vertical < 0 && !query()) setZone("tabs");
      return;
    }
    choose(next.index);
    const y = grid.rows[next.row]!.y;
    scroll(clamp(revealOffset(offset(), room(), y, y + CELL)));
  }
  function setZone(to: Zone) {
    if (to === "tabs") highlightTab(atTab());
    if (to === "tones") highlightTone(tone());
    focus(to);
  }
  function setTone(index: number) {
    writeSetting("/com/lantharos/luft/emoji-skin-tone", "'" + tones[index] + "'");
    focus("grid");
  }
  return {
    size: () => ({ width: 394, height: 414 }),
    key(key) {
      pointer.rest();
      const here = zone();
      if (key.key === "Escape") {
        if (toneOpen()) setZone("tone");
        else if (query()) { line.set(""); reset(); }
        else close();
        return;
      }
      if (key.key === "Tab" || key.key === "ISO_Left_Tab") {
        const i = Math.max(0, zones.indexOf(here));
        return setZone(zones[(i + (key.shift ? -1 : 1) + zones.length) % zones.length]!);
      }
      const item = current();
      const horizontal = key.key === "Left" ? -1 : key.key === "Right" ? 1 : 0;
      const vertical = key.key === "Up" ? -1 : key.key === "Down" ? 1 : 0;
      const enter = key.key === "Return" || key.key === "KP_Enter";
      if (enter || (here !== "grid" && key.key === "space")) {
        if (here === "tones") return setTone(focusedTone());
        if (here === "tone") return setZone("tones");
        if (here === "tabs") return change(focusedTab());
        if (item) use(item, key.ctrl);
        return;
      }
      const editing = here === "grid" && !!query() && (key.shift || key.ctrl || line.selecting());
      if (vertical || (horizontal && !editing)) {
        if (here === "grid") return move(horizontal, vertical);
        if (here === "tone") return setZone("tabs");
        if (vertical) return setZone(vertical > 0 ? "grid" : "tone");
        if (here === "tones") return highlightTone((focusedTone() + horizontal + tones.length) % tones.length);
        const count = tabs().length;
        if (count) {
          const index = (focusedTab() + horizontal + count) % count;
          highlightTab(index);
          showTab(index);
        }
        return;
      }
      if (item && key.ctrl && key.key === "c" && !line.selecting()) return use(item, true);
      line.key(key);
    },
    node: <view class="flex-col grow min-h-0">
      <view class="items-center gap-2 shrink-0 h-[38px]">
        <view class="grow min-w-0 h-full rounded-full bg-fill-13 items-center" style={{ gap: GAP, padding: [0, PADDING, 0, PADDING] }}
          onHover={textCursor()} onClick={() => focus("grid")} onDrag={placing(PADDING + ICON + GAP)}>
          <Glyph name="system-search" size={ICON} tint={palette.quiet} />
          <view class="grow min-w-0 flex-col pb-0.5">{search}</view>
        </view>
        <view class="size-9 items-center justify-center rounded-full hover:bg-fill-10 font-emoji text-xl text-ink" style={() => ({ background: zone() === "tone" ? palette.plate : undefined })} onClick={() => setZone(toneOpen() ? "grid" : "tones")}>
          {() => "✋" + SKIN_TONES[tone()]}
        </view>
      </view>
      <view class="shrink-0 h-[50px] items-center" onScroll={(delta, sideways) => scrollTabs(delta || sideways)}>
        {() => toneOpen() ? tones.map((_, index) => <view style={() => ({ ...(index === focusedTone() ? chosen : cell), width: 60, height: CELL })} {...pointer.onto(() => highlightTone(index))} onClick={() => setTone(index)}>
            <view class="font-emoji text-xl text-ink">{"✋" + SKIN_TONES[index]}</view>
          </view>) :
          tabs().slice(firstTab(), firstTab() + TABS).map((item, index) => {
            const at = index + firstTab();
            return <view class="w-[41px] h-10 items-center justify-center rounded-xl hover:bg-fill-10" style={() => ({ background: zone() === "tabs" && focusedTab() === at ? palette.plate : undefined })} onClick={() => change(at)}>
              {item.icon ? <Glyph name={item.icon} /> : <view class="text-base text-ink">{item.glyph}</view>}
              {() => item === selected() && <view class="absolute bottom-0 w-4 h-[3px] rounded-full bg-ink" />}
            </view>;
          })}
      </view>
      <view class="relative grow min-h-0 overflow-hidden" onLayout={(_, height) => measure(height)}
        style={() => ({ scrollFade: scrollFade(offset(), length() - room() - offset()) })}
        onScroll={(delta) => { pointer.use(); scroll(clamp(offset() + delta)); }}>
        {() => query() && !length() && <view class="text-sm text-quiet p-3">{t("emoji-no-results")}</view>}
        <For each={visible} by={(row) => row.y}>
          {(row) => <view class="absolute" style={() => ({
            inset: [row().y - offset(), null, null, 0], width: 360, height: row().height,
          })}>
            {() => row().title ? <view class="pt-2.5 px-1 text-[13px] font-medium text-quiet">{row().title}</view> :
              row().cells.map((entry) => {
                const item = entry.item;
                return <view style={() => ({
                  ...(zone() === "grid" && entry.index === choice() ? chosen : cell), width: CELL * entry.span, height: CELL,
                })} onClick={() => use(item)} onMenu={() => use(item, true)}
                  {...pointer.onto(() => { if (!toneOpen()) { choose(entry.index); focus("grid"); } })}>
                  <view style={item.kind === "emoji" ? picture : item.kind === "character" ? character : label}>
                    {() => item.kind === "emoji" ? withTone(item, tone()) : item.face}
                  </view>
                </view>;
              })}
          </view>}
        </For>
        {() => length() > room() && <view class="absolute rounded-full bg-fill-32" style={{
          width: 5, height: Math.max(20, room() * room() / length()),
          inset: [(room() - Math.max(20, room() * room() / length())) * offset() / (length() - room()), 0, null, null],
        }} />}
      </view>
      <view class="items-center h-8 shrink-0 px-1 text-[13px] text-quiet truncate">
        {() => { const item = current();
          if (zone() === "tone" || toneOpen()) return t("emoji-skin-tone");
          if (zone() === "tabs") return tabs()[focusedTab()]?.title;
          return item ? describe(item) : ""; }}
      </view>
    </view>,
  };
}
