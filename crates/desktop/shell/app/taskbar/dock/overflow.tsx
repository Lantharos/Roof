import { createMemo, createSignal, For, symbol, untrack } from "@lantharos/adler";

import { palette } from "../../../../../../app/look/palette.ts";
import { buttonMenu } from "../menu.ts";
import { appEntries } from "../../start/pins/menu.tsx";
import { focusable } from "../keyboard/focus.ts";
import { closePreviews } from "../previews/state.ts";
import { launcherEntry } from "./indicators.tsx";
import type { Group } from "./groups.ts";
import type { Slot } from "./dock.tsx";

export function dockSize(room: () => number) {
  const [length, measure] = createSignal(0);
  return { room: () => room() + length(), measure };
}

function rank(group: Group) {
  if (group.windows.some(window => window.activated)) return 2;
  return Number(group.windows.some(window => window.urgent) || !!launcherEntry(group.key)?.urgent);
}

export function split(all: Group[], slot: Slot) {
  const { button, gap } = slot.metrics;
  const slots = Math.max(1, Math.floor((slot.dock!.room() + gap) / (button + gap)));
  if (all.length <= slots) return { shown: all, hidden: [] };
  const kept = new Set(all.toSorted((a, b) => rank(b) - rank(a)).slice(0, slots - 1));
  return { shown: all.filter(item => kept.has(item)), hidden: all.filter(item => !kept.has(item)) };
}

export function MoreApps({ slot, items }: { slot: Slot; items: () => Group[] }) {
  const { button: size, buttonRadius } = slot.metrics;
  const members = createMemo(() => items().map(group => `${group.key}:${group.windows.map(window => window.id)}`).join());
  const listed = createMemo(() => {
    members();
    return untrack(items);
  });
  const menu = buttonMenu(slot, () => listed().map(group => ({
    label: group.app.name || group.windows[0]!.title,
    icon: group.app.icon ? { src: group.app.icon, symbolic: false } : null,
    children: () => appEntries(group.app, false, group.windows),
  })), closePreviews);
  const open = () => menu.show(size / 2, size / 2);
  const focused = focusable({ id: slot.output + ":overflow", output: slot.output, edge: slot.edge, order: [...slot.order, Number.MAX_SAFE_INTEGER], activate: open });
  return <view class="items-center justify-center hover:bg-hover active:bg-pressed"
    style={() => ({ width: size, height: size, radius: buttonRadius, background: focused() ? palette.focus : undefined })}
    onClick={open} onMenu={menu.show}>
    <For each={() => listed().flatMap(group => group.windows.map(window => window.id))} by={id => id}>
      {id => <view class="absolute inset-0" represents={[id()]} />}
    </For>
    <image class="size-5" src={symbol("view-more-horizontal")} tint={palette.ink} fit="contain" />
    {menu.view}
  </view>;
}
