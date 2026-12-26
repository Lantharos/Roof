import { For } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { MenuItem, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, connections, openSettings, vpn, type LinkKind } from "../state.ts";
import type { TileSpec } from "../tiles.tsx";

interface Connection {
  path: string;
  name: string;
  active: string | boolean | null;
  connecting: boolean;
}

function tile(kind: Exclude<LinkKind, "wired"> | "vpn", id: string, icon: string): TileSpec {
  const tunnel = kind === "vpn";
  const settings = tunnel ? "network/vpn" : "network";
  const items = (): Connection[] => tunnel ? vpn() ?? [] : connections(kind);
  const current = () => items().find(item => item.active);
  const toggle = (item: Connection) => act(tunnel ? "vpn" : "wired", {
    path: typeof item.active === "string" ? item.active : item.path, on: !item.active,
  });
  const names = { phone: "network-menu-phone", mobile: "network-menu-mobile", tether: "network-menu-tether", vpn: "network-menu-vpn" };
  const name = () => t(names[kind]);
  const checked = () => !!current();
  return {
    id, name, settings, checked, icon: () => icon, title: name,
    subtitle: () => current()?.connecting ? t("quick-settings-connecting") : current()?.name || t("quick-settings-disconnected"),
    shown: () => items().length > 0,
    press: () => {
      const active = items().filter(item => item.active);
      for (const item of active.length ? active : items().slice(0, 1)) toggle(item);
    },
    menu: () => <ToggleMenu title={name()} icon={icon} on={checked}>
      <For each={items} by={item => item.path}>
        {item => <MenuItem label={() => item().name || name()} checked={() => !!item().active} run={() => toggle(item())} />}
      </For>
      <MenuSeparator />
      <MenuItem label={() => t(tunnel ? "network-menu-vpn-settings" : "taskbar-network-settings")} run={() => openSettings(settings)} />
    </ToggleMenu>,
  };
}

export function networkExtras() {
  return [
    tile("phone", "network-1", "phone"),
    tile("mobile", "network-3", "network-cellular"),
    tile("tether", "network-4", "bluetooth-active"),
    tile("vpn", "network-5", "network-vpn"),
  ];
}
