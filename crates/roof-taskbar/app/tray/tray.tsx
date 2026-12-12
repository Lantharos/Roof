import { createSignal, post, tw } from "@lantharos/adler";

import type { MenuEntry } from "../../../../app/menu/entries.ts";
import { Menu } from "../../../../app/menu/menu.tsx";
import { tray, trayMenu, type TrayEntry, type TrayItem } from "../feeds.ts";
import { Preview } from "./preview.tsx";

const button = tw("group h-10 flex items-center px-[7px] rounded-xl hover:bg-hover active:bg-pressed");
const openButton = tw("group h-10 flex items-center px-[7px] rounded-xl bg-pressed");

function entries(id: string, list: TrayEntry[]): MenuEntry[] {
  return list.map((entry): MenuEntry => {
    if ("separator" in entry) return "separator";
    const base = { label: entry.label, enabled: entry.enabled, icon: entry.icon };
    if (entry.children) return { ...base, children: () => entries(id, entry.children!) };
    return { ...base, checked: entry.checked, run: () => post("tray", { action: "choose", id, entry: entry.id }) };
  });
}

function itemEntry(item: TrayItem): MenuEntry {
  const activate = () => post("tray", { action: "activate", id: item.id });
  if (!item.menu) return { label: item.title, icon: item.icon, run: activate };
  return {
    label: item.title,
    icon: item.icon,
    open: () => post("tray", { action: "menu", id: item.id }),
    children: () => {
      const loaded = trayMenu();
      if (loaded?.id !== item.id) return undefined;
      const list = entries(item.id, loaded.entries);
      if (item.onlyMenu) return list;
      return [{ label: `Open ${item.title}`, run: activate }, ...(list.length > 0 ? ["separator" as const, ...list] : [])];
    },
  };
}

export function Tray() {
  const [open, setOpen] = createSignal(false);
  const items = () => tray() ?? [];
  return () =>
    items().length > 0 && (
      <view style={() => (open() ? openButton : button)} onClick={() => setOpen(!open())}>
        <view class="group-active:squeeze">
          <Preview icons={items().map((item) => item.icon)} />
        </view>
        {() => open() && <Menu entries={() => items().map(itemEntry)} onClose={() => setOpen(false)} />}
      </view>
    );
}
