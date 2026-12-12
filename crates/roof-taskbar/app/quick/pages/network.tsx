import { For, onCleanup } from "@lantharos/adler";

import { network } from "../../feeds.ts";
import { MenuItem, MenuNote, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, openSettings, wifi, type Network } from "../state.ts";

export function signal(strength: number): string {
  const level = strength > 80 ? "excellent" : strength > 55 ? "good" : strength > 30 ? "ok" : strength > 5 ? "weak" : "none";
  return `network-wireless-signal-${level}`;
}

function join(point: Network) {
  if (point.active) return act("disconnect");
  if (point.secured) return openSettings("wifi");
  act("join", { path: point.path, ssid: point.ssid });
}

export function WifiMenu() {
  act("browse", { on: true });
  onCleanup(() => act("browse", { on: false }));
  const networks = () => wifi()?.networks ?? [];
  return (
    <ToggleMenu icon="network-wireless" title="Wi-Fi" on={() => wifi()?.enabled ?? false}>
      {() => (wifi()?.enabled ? null : <MenuNote text={() => "Wi-Fi is off"} />)}
      <For each={networks} by={(point) => point.ssid}>
        {(point) => <MenuItem icon={() => signal(point().strength)} label={() => point().ssid} checked={() => point().active} run={() => join(point())} />}
      </For>
      <MenuSeparator />
      <MenuItem label={() => "Wi-Fi settings"} run={() => openSettings("wifi")} />
    </ToggleMenu>
  );
}

export function WiredMenu() {
  return (
    <ToggleMenu icon="network-wired" title="Wired" on={() => network()?.kind === "wired"}>
      <MenuItem icon={() => "network-wired"} label={() => (network()?.kind === "wired" ? "Connected" : "Disconnected")} checked={() => network()?.kind === "wired"} run={() => {}} />
      <MenuSeparator />
      <MenuItem label={() => "Network settings"} run={() => openSettings("network")} />
    </ToggleMenu>
  );
}
