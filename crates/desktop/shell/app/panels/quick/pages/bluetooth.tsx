import { For } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { MenuItem, MenuNote, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, bluez, openSettings } from "../state.ts";

export function BluetoothMenu() {
  const devices = () => bluez()?.devices ?? [];
  return (
    <ToggleMenu icon="bluetooth-active" title={t("bluetooth-title")} on={() => bluez()?.powered ?? false}>
      {() => (devices().length === 0 ? <MenuNote text={() => (bluez()?.powered ? t("quick-settings-no-devices") : t("quick-settings-bluetooth-off"))} /> : null)}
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
      <MenuItem label={() => t("bluetooth-settings")} run={() => openSettings("bluetooth")} />
    </ToggleMenu>
  );
}
