import { For, onCleanup } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { quick } from "../../frame/status.ts";
import { MenuItem, MenuNote, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, openSettings, wifi, wired, type Ethernet, type Network } from "../state.ts";

export function signal(strength: number): string {
  const level = strength > 80 ? "excellent" : strength > 55 ? "good" : strength > 30 ? "ok" : strength > 5 ? "weak" : "none";
  return `network-wireless-signal-${level}`;
}

function join(point: Network) {
  if (point.active) return act("disconnect");
  if (point.enterprise) return openSettings("network/wifi");
  act("join", { path: point.path, ssid: point.ssid });
  quick.close();
}

export function WifiMenu() {
  act("browse", { on: true });
  onCleanup(() => act("browse", { on: false }));
  const networks = () => wifi()?.networks ?? [];
  return (
    <ToggleMenu icon="network-wireless" title={t("network-menu-wifi")} on={() => wifi()?.enabled ?? false}>
      {() => (wifi()?.enabled ? null : <MenuNote text={() => t("quick-settings-wifi-off")} />)}
      <For each={networks} by={(point) => point.ssid}>
        {(point) => <MenuItem icon={() => signal(point().strength)} label={() => point().ssid} checked={() => point().active} run={() => join(point())} />}
      </For>
      <MenuSeparator />
      <MenuItem label={() => t("quick-settings-wifi-settings")} run={() => openSettings("network/wifi")} />
    </ToggleMenu>
  );
}

export function toggleWired(device?: Ethernet) {
  const devices = device ? [device] : wired() ?? [];
  const connected = devices.filter((entry) => entry.active);
  for (const target of connected.length ? connected : devices.slice(0, 1)) {
    act("wired", { path: target.path, on: !target.active });
  }
}

export function WiredMenu() {
  const devices = () => wired() ?? [];
  return (
    <ToggleMenu icon="network-wired" title={t("network-device-wired")} on={() => devices().some((device) => device.active)}>
      <For each={devices} by={(device) => device.path}>
        {(device) => (
          <MenuItem
            icon={() => "network-wired"}
            label={() => devices().length > 1 ? device().name : device().connecting ? t("quick-settings-connecting") : device().active ? t("quick-settings-connected") : t("quick-settings-disconnected")}
            checked={() => device().active}
            run={() => toggleWired(device())}
          />
        )}
      </For>
      <MenuSeparator />
      <MenuItem label={() => t("taskbar-network-settings")} run={() => openSettings("network")} />
    </ToggleMenu>
  );
}
