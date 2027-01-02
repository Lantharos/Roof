import { createEffect, createMemo, createSignal, For, tw, untrack } from "@lantharos/adler";
import { app, feed, post, toplevels } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Scroller, type Scroll } from "../../../../../app/controls/scroller.tsx";
import { locked } from "../feeds.ts";
import { Glyph } from "../glyph.tsx";
import { Modal } from "../modal.tsx";
import { suppliedPanel } from "../panels/frame/panel.ts";
import { isEnter } from "../../../../../app/input/keys.ts";

interface Sheet {
  serial: number;
  names: string[];
  apps: string[];
}

type Peer = [id: string, alias: string, kind: string, model: string, verified: boolean];

interface Target {
  key: string;
  title: string;
  detail?: string;
  device?: string;
  app?: string;
  icon: string;
}

const request = feed<Sheet>("send-sheet");
const peers = feed<Peer[]>("send-peers");
const row = tw("shrink-0 h-12 items-center gap-3 px-3 rounded-xl hover:bg-fill-13 active:bg-fill-20");
const focused = tw("shrink-0 h-12 items-center gap-3 px-3 rounded-xl bg-fill-13 active:bg-fill-20");

function choose(sheet: Sheet, target?: Target) {
  post("send-choice", { serial: sheet.serial, app: target?.app, device: target?.device });
}

export function SendSheet() {
  const focus = createMemo(() => JSON.stringify(toplevels().find((item) => item.activated), ["appId", "pid"]));
  createEffect(() => {
    const window = focus() && JSON.parse(focus()!);
    post("send-focus", !locked() && window?.pid ? { app: window.appId, pid: window.pid } : null);
  });
  createEffect(() => {
    const sheet = request();
    if (sheet && locked()) choose(sheet);
  });
  const modal = suppliedPanel(() => locked() ? null : request());
  return <For each={modal.items} by={(sheet) => sheet.serial}>{(sheet) => <Dialog sheet={sheet()} open={modal.open} />}</For>;
}

function Dialog(props: { sheet: Sheet; open: () => boolean }) {
  const sheet = props.sheet;
  const [selection, select] = createSignal("");
  const cancel = () => choose(sheet);
  const nearby = createMemo<Target[]>(() => (peers() ?? []).map(([id, title, kind, model]) => ({
    key: "peer:" + id, title, device: id, detail: model, icon: kind === "mobile" ? "phone" : "computer",
  })));
  const apps = createMemo<Target[]>(() => sheet.apps.map((id) => {
    const target = app(id);
    return { key: id, app: id, title: target.name, icon: target.icon };
  }).sort((a, b) => a.title.localeCompare(b.title)));
  const targets = createMemo(() => [...nearby(), ...apps()]);
  createEffect(() => {
    const first = targets()[0];
    if (first && !untrack(selection)) select(first.key);
  });
  let scroll: Scroll;
  function move(step: number) {
    const items = targets();
    if (!items.length) return;
    const from = items.findIndex((item) => item.key === selection());
    const to = from === -1 ? (step > 0 ? 0 : items.length - 1) : (from + step + items.length) % items.length;
    select(items[to]!.key);
    const top = to * 48 + (to < nearby().length ? 28 : nearby().length ? 64 : 130);
    scroll.reveal(top, top + 48);
  }
  function rows(entries: () => Target[]) {
    return <For each={entries} by={(entry) => entry.key}>{(entry) => (
      <view style={() => selection() === entry().key ? focused : row} onClick={() => choose(sheet, entry())}>
        {() => entry().app && entry().icon ? <image class="size-7" src={entry().icon} fit="contain" /> :
          <Glyph name={entry().icon || "application-x-executable"} size={24} />}
        <view class="grow flex-col">
          <view class="text-sm text-ink truncate">{() => entry().title}</view>
          {() => !!entry().detail && <view class="text-xs text-quiet truncate">{entry().detail}</view>}
        </view>
      </view>
    )}</For>;
  }
  return <Modal dim open={props.open} onClose={cancel} onKey={(key) => {
    if (key.key === "Escape") cancel();
    if (key.key === "Up" || key.key === "Down" || key.key === "Tab" || key.key === "ISO_Left_Tab") move(key.shift || key.key === "Up" ? -1 : 1);
    if (isEnter(key)) {
      const target = targets().find((item) => item.key === selection());
      if (target) choose(sheet, target);
    }
  }}>
    <view class="w-[412px] flex-col p-5 gap-3 rounded-[26px] glass bg-glass-deep border border-ink/10" style={{ maxHeight: 490 }}>
      <view class="shrink-0 gap-3 items-center">
        <Glyph name="document-send" size={24} />
        <view class="grow text-lg font-semibold text-ink truncate">
          {sheet.names.length === 0 ? t("post-send-text") : sheet.names.length === 1 ? t("send-sheet-title-one", { name: sheet.names[0]! }) : t("send-sheet-title", { count: sheet.names.length })}
        </view>
      </view>
      <Scroller scroll={(api) => scroll = api}>
        <view class="h-7 text-[13px] font-medium text-quiet">{t("send-nearby")}</view>
        {() => nearby().length ? rows(nearby) : <view class="flex-col gap-1 py-3 px-3 rounded-xl bg-fill-8">
          <view class="text-sm text-ink">{t("send-looking")}</view>
          <view class="text-xs text-quiet">{t("send-hint")}</view>
        </view>}
        {() => apps().length > 0 && <view class="h-9 pt-3 text-[13px] font-medium text-quiet">{t("send-sheet-apps")}</view>}
        {rows(apps)}
      </Scroller>
      <view class="justify-end shrink-0">
        <view class="rounded-full px-5 py-2 bg-action hover:bg-fill-20 text-sm text-ink" onClick={cancel}>{t("send-cancel")}</view>
      </view>
    </view>
  </Modal>;
}
