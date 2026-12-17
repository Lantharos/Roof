import { For, onCleanup } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { network } from "../../../feeds.ts";
import { quick } from "../quick.tsx";
import { MenuItem, MenuNote, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, openSettings, wifi, type Network } from "../state.ts";

export function signal(strength: number): string {
  const level = strength > 80 ? "excellent" : strength > 55 ? "good" : strength > 30 ? "ok" : strength > 5 ? "weak" : "none";
  return `network-wireless-signal-${level}`;
}

function join(point: Network) {
  if (point.active) return act("disconnect");
  if (point.enterprise) return openSettings("wifi");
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
      <MenuItem label={() => t("quick-settings-wifi-settings")} run={() => openSettings("wifi")} />
    </ToggleMenu>
  );
}

export function WiredMenu() {
  return (
    <ToggleMenu icon="network-wired" title={t("network-device-wired")} on={() => network()?.kind === "wired"}>
      <MenuItem icon={() => "network-wired"} label={() => (network()?.kind === "wired" ? t("quick-settings-connected") : t("quick-settings-disconnected"))} checked={() => network()?.kind === "wired"} run={() => {}} />
      <MenuSeparator />
      <MenuItem label={() => t("taskbar-network-settings")} run={() => openSettings("network")} />
    </ToggleMenu>
  );
}
