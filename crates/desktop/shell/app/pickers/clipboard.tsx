import { createMemo, createSignal, For, tw } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { pointing } from "../../../../../app/input/pointing.ts";
import { Menu } from "../../../../../app/menu/menu.tsx";
import { Scroller, type Scroll } from "../../../../../app/controls/scroller.tsx";
import { clipboardEntries, pasteEntry, copyEntry, type ClipboardEntry } from "./index.ts";
import { close, type Panel } from "./pickers.tsx";

const row = tw("shrink-0 flex-col rounded-xl px-3 py-2 overflow-hidden");
const selected = tw("shrink-0 flex-col rounded-xl px-3 py-2 bg-fill-13 hover:bg-fill-20 overflow-hidden");
const height = (entry: ClipboardEntry) => entry.kind === "image" ? 144 : 54;
const total = (entries: ClipboardEntry[]) => entries.reduce((value, entry) => value + height(entry), 0);

export function Clipboard(): Panel {
  const [choice, select] = createSignal(0);
  const [menu, open] = createSignal<number | null>(null);
  const entries = clipboardEntries;
  const highlighted = createMemo(() => Math.min(choice(), entries().length - 1));
  const pointer = pointing();
  let scroll: Scroll;
  function move(step: number) {
    const i = Math.max(0, Math.min(entries().length - 1, highlighted() + step));
    select(i);
    const top = total(entries().slice(0, i));
    scroll.reveal(top, top + (entries()[i] ? height(entries()[i]!) : 0));
  }
  function use(entry: ClipboardEntry, copy = false) {
    close();
    if (copy) copyEntry(entry);
    else pasteEntry(entry);
  }
  const remove = (id?: number) => post("picker", { action: "remove", id });
  return {
    size: () => ({ width: 420, height: entries().length ? Math.min(480, total(entries()) + 56) : 60 }),
    key(key) {
      if (menu() !== null) return;
      pointer.rest();
      const entry = entries()[highlighted()];
      if (key.key === "Escape") close();
      else if (key.key === "Down" || key.key === "Up") move(key.key === "Down" ? 1 : -1);
      else if (entry && (key.key === "Return" || key.key === "KP_Enter")) use(entry, key.ctrl);
      else if (entry && key.ctrl && key.key === "c") use(entry, true);
      else if (entry && key.key === "Delete") remove(entry.id);
      else if (entry && key.key === "Menu") open(entry.id);
    },
    node: <view class="flex-col grow min-h-0">
      {() => !entries().length && <view class="h-[38px] justify-center items-center"><view class="text-sm text-quiet">{t("clipboard-empty")}</view></view>}
      <Scroller scroll={(api) => scroll = api}>
        <For each={entries} by={(entry) => entry.id}>
          {(entry) => {
            const value = entry();
            return <view style={() => ({ ...(entries()[highlighted()]?.id === value.id ? selected : row), height: height(value) })}
              {...pointer.onto(() => select(entries().indexOf(entry())))}
              onClick={() => use(value)} onMenu={() => open(value.id)}>
              {value.kind === "text" ?
                <view class="text-sm text-ink truncate">{value.text.slice(0, 256)}</view> :
                <image style={{ width: 374, height: 128 }} src={value.src} fit="contain" />}
              {() => menu() === value.id && <Menu entries={() => [
                { label: t("clipboard-paste"), run: () => use(value) },
                { label: t("clipboard-copy"), run: () => use(value, true) },
                ...(value.kind === "text" ? [{ label: t("post-send-text"), run: () => { close(); post("picker", { action: "send", id: value.id }); } }] : []),
                { label: t("clipboard-remove"), run: () => remove(value.id) },
              ]} onClose={() => open(null)} />}
            </view>;
          }}
        </For>
      </Scroller>
      {() => !!entries().length && <view class="justify-end shrink-0 h-[34px] pt-1">
        <view class="rounded-full px-3 items-center text-xs text-ink hover:bg-fill-10" onClick={() => remove()}>{t("clipboard-clear-all")}</view>
      </view>}
    </view>,
  };
}
