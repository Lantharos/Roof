import { For } from "@lantharos/adler";

import { MenuItem, MenuNote, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, bluez, openSettings } from "../state.ts";

export function BluetoothMenu() {
  const devices = () => bluez()?.devices ?? [];
  return (
    <ToggleMenu icon="bluetooth-active" title="Bluetooth" on={() => bluez()?.powered ?? false}>
      {() => (devices().length === 0 ? <MenuNote text={() => (bluez()?.powered ? "No devices" : "Bluetooth is off")} /> : null)}
      <For each={devices} by={(device) => device.path}>
        {(device) => (
          <MenuItem
            icon={() => device().icon || "bluetooth-active"}
            label={() => device().name}
            checked={() => device().connected}
            run={() => act("device", { path: device().path, on: !device().connected })}
          />
        )}
      </For>
      <MenuSeparator />
      <MenuItem label={() => "Bluetooth settings"} run={() => openSettings("bluetooth")} />
    </ToggleMenu>
  );
}
