import { createSignal, post, tw } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { Menu, type MenuProps } from "../../../../../app/menu/menu.tsx";
import { tray, trayMenu, type TrayEntry, type TrayItem } from "../feeds.ts";
import { Preview } from "./preview.tsx";

const button = tw("group h-10 flex items-center px-[7px] rounded-xl hover:bg-hover active:bg-pressed");
const openButton = tw("group h-10 flex items-center px-[7px] rounded-xl bg-pressed");

const send = (request: Record<string, unknown>) => post("tray", request);

function loaded(id: string): TrayEntry[] | undefined {
  const menu = trayMenu();
  return menu?.id === id ? menu.entries : undefined;
}

function childrenOf(list: TrayEntry[], entry: number): TrayEntry[] | undefined {
  for (const candidate of list) {
    if ("separator" in candidate || !candidate.children) continue;
    if (candidate.id === entry) return candidate.children;
    const nested = childrenOf(candidate.children, entry);
    if (nested) return nested;
  }
  return undefined;
}

function entries(item: string, list: TrayEntry[]): MenuEntry[] {
  return list.map((entry): MenuEntry => {
    if ("separator" in entry) return "separator";
    const base = { label: entry.label, enabled: entry.enabled, icon: entry.icon };
    if (!entry.children) return { ...base, checked: entry.checked, run: () => send({ action: "choose", entry: entry.id }) };
    return {
      ...base,
      open: () => send({ action: "submenu", entry: entry.id, opened: true }),
      close: () => send({ action: "submenu", entry: entry.id, opened: false }),
      children: () => {
        const menu = loaded(item);
        return menu && entries(item, childrenOf(menu, entry.id) ?? []);
      },
    };
  });
}

function itemEntry(item: TrayItem): MenuEntry {
  const activate = () => send({ action: "activate", id: item.id });
  if (!item.menu) return { label: item.title, icon: item.icon, run: activate };
  return {
    label: item.title,
    icon: item.icon,
    open: () => send({ action: "menu", id: item.id }),
    close: () => send({ action: "closeMenu" }),
    children: () => {
      const menu = loaded(item.id);
      if (!menu) return undefined;
      const list = entries(item.id, menu);
      if (item.onlyMenu) return list;
      return [{ label: t("tray-open-app", { appName: item.title }), run: activate }, ...(list.length > 0 ? ["separator" as const, ...list] : [])];
    },
  };
}

export function Tray({ side }: Pick<MenuProps, "side">) {
  const [open, setOpen] = createSignal(false);
  const items = () => tray() ?? [];
  const close = () => {
    send({ action: "closeMenu" });
    setOpen(false);
  };
  return () =>
    items().length > 0 && (
      <view style={() => (open() ? openButton : button)} onClick={() => (open() ? close() : setOpen(true))} onMenu={() => setOpen(true)}>
        <view class="group-active:squeeze">
          <Preview icons={items().map((item) => item.icon)} />
        </view>
        {() => open() && <Menu side={side} entries={() => items().map(itemEntry)} onClose={close} />}
      </view>
    );
}
