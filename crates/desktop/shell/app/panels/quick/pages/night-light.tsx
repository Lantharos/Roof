import { createMemo } from "@lantharos/adler";

import { formats, t } from "../../../../../../../app/i18n/index.ts";
import { desktop } from "../../../feeds.ts";
import { MenuItem, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, nightLight, openSettings, writeSetting } from "../state.ts";

const ENABLED = "/com/lantharos/kestrel/night-light/enabled";

export const nightLightOn = () => (nightLight()?.enabled ?? false) && !nightLight()?.paused;

function clock(hours: number): string {
  const at = new Date();
  at.setHours(Math.floor(hours), Math.round((hours % 1) * 60), 0, 0);
  return at.toLocaleTimeString(formats(), { hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour ?? false });
}

export function nightLightSubtitle(): string {
  const state = nightLight();
  if (!state?.enabled) return t("quick-settings-off");
  if (state.paused) return t("night-light-paused");
  return state.active ? t("night-light-until", { time: clock(state.to ?? 6) }) : t("night-light-from", { time: clock(state.from ?? 20) });
}

export function toggleNightLight() {
  if (nightLightOn()) return writeSetting(ENABLED, "false");
  if (!nightLight()?.enabled) writeSetting(ENABLED, "true");
  if (nightLight()?.paused) act("night-light-pause", { on: false });
}

export function NightLightMenu() {
  const enabled = createMemo(() => nightLight()?.enabled ?? false);
  return (
    <ToggleMenu icon="night-light" title={t("night-light-title")} on={nightLightOn}>
      {() => enabled() && <MenuItem ornament label={() => t("night-light-pause")} checked={() => nightLight()?.paused ?? false} run={() => act("night-light-pause", { on: !nightLight()?.paused })} />}
      {() => enabled() && <MenuSeparator />}
      <MenuItem ornament label={() => t("night-light-settings")} run={() => openSettings("display")} />
    </ToggleMenu>
  );
}
