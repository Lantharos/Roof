import { createEffect, after, createSignal, For } from "@lantharos/adler";

import { formats, t } from "../../../../../../../app/i18n/index.ts";
import { desktop } from "../../../feeds.ts";
import { MenuItem, MenuSeparator, PlainMenu, ToggleMenu } from "../menu.tsx";
import { Slider } from "../slider.tsx";
import { act, keyboard, openSettings, profiles, writeSetting } from "../state.ts";

createEffect(() => {
  const active = profiles()?.active;
  const last = desktop()?.lastProfile;
  if (last && active && active !== "balanced" && active !== last) {
    writeSetting("/com/lantharos/luft/last-selected-power-profile", JSON.stringify(active));
  }
});

export function toggleProfile() {
  const state = profiles();
  if (!state) return;
  const last = desktop()?.lastProfile;
  const other = last && state.profiles.includes(last) ? last : state.profiles.find(item => item !== "balanced");
  if (other) act("profile", { profile: state.active === "balanced" ? other : "balanced" });
}

const PROFILE_NAMES: Record<string, string> = { "power-saver": "power-profile-power-saver", balanced: "power-profile-balanced", performance: "power-profile-performance" };
const PROFILE_ICONS: Record<string, string> = {
  "power-saver": "power-profile-power-saver",
  balanced: "power-profile-balanced",
  performance: "power-profile-performance",
};
const DURATIONS: [number, string][] = [
  [0, "caffeine-until-turned-off"],
  [30, "caffeine-30-minutes"],
  [60, "caffeine-1-hour"],
  [120, "caffeine-2-hours"],
];

export function profileName(profile: string | null | undefined): string {
  const known = PROFILE_NAMES[profile ?? "balanced"];
  return known ? t(known) : (profile ?? "");
}
export const profileIcon = (profile: string | null | undefined) => PROFILE_ICONS[profile ?? "balanced"] ?? "power-profile-balanced";

export function PowerMenu() {
  return (
    <ToggleMenu icon={profileIcon(profiles()?.active)} title={t("power-profile-title")} on={() => profiles()?.active !== "balanced"}>
      <For each={() => profiles()?.profiles ?? []} by={(profile) => profile}>
        {(profile) => (
          <MenuItem
            icon={() => profileIcon(profile())}
            label={() => profileName(profile())}
            checked={() => profiles()?.active === profile()}
            run={() => act("profile", { profile: profile() })}
          />
        )}
      </For>
      <MenuSeparator />
      <MenuItem label={() => t("power-profile-settings")} run={() => openSettings("power")} />
    </ToggleMenu>
  );
}

const [awakeUntil, setAwakeUntil] = createSignal<number | null | undefined>(undefined);
let stopTimer = () => {};

export const awake = () => awakeUntil() !== undefined;

export function keepAwake(minutes: number | null) {
  stopTimer();
  stopTimer = () => {};
  if (minutes === null) {
    setAwakeUntil(undefined);
    return act("awake", { on: false });
  }
  const until = minutes === 0 ? null : Date.now() + minutes * 60_000;
  setAwakeUntil(until);
  act("awake", { on: true });
  if (until !== null) stopTimer = after(until - Date.now(), () => keepAwake(null));
}

export function awakeSubtitle(): string {
  const until = awakeUntil();
  if (until === undefined) return t("quick-settings-off");
  if (until === null) return t("caffeine-until-turned-off");
  const time = new Date(until).toLocaleTimeString(formats(), { hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour ?? false });
  return t("caffeine-until", { time });
}

export function AwakeMenu() {
  const chosen = (minutes: number) => {
    const until = awakeUntil();
    if (until === undefined) return false;
    return minutes === 0 ? until === null : until !== null;
  };
  return (
    <PlainMenu>
      {DURATIONS.map(([minutes, label]) => (
        <MenuItem ornament label={() => t(label)} checked={() => chosen(minutes)} run={() => keepAwake(minutes)} />
      ))}
    </PlainMenu>
  );
}

export function KeyboardMenu() {
  const level = () => keyboard()?.level ?? 0;
  const steps = () => keyboard()?.steps ?? 0;
  const set = (level: number) => act("backlight", { level });
  return (
    <ToggleMenu icon="keyboard-brightness" title={t("backlight-title")} on={() => level() > 0}>
      {() => steps() > 3 ? (
        <view class="flex px-2.5">
          <Slider label={() => t("backlight-title")} value={() => level() / 100} set={(value) => set(Math.round(value * 100))} />
        </view>
      ) : (
        <view class="flex-col">
          <MenuItem ornament label={() => t("backlight-off")} checked={() => level() === 0} run={() => set(0)} />
          {() => steps() === 3 && <MenuItem ornament label={() => t("backlight-low")} checked={() => level() === 50} run={() => set(50)} />}
          <MenuItem ornament label={() => t("backlight-high")} checked={() => level() === 100} run={() => set(100)} />
        </view>
      )}
    </ToggleMenu>
  );
}
