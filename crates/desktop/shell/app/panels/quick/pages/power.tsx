import { after, createSignal, For, tw } from "@lantharos/adler";

import { formats, t } from "../../../../../../../app/i18n/index.ts";
import { desktop } from "../../../feeds.ts";
import { MenuItem, MenuSeparator, PlainMenu, ToggleMenu } from "../menu.tsx";
import { act, keyboard, openSettings, profiles } from "../state.ts";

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

const level = tw("size-9 flex items-center justify-center rounded-full bg-fill-8 hover:bg-fill-14");
const levelOn = tw("size-9 flex items-center justify-center rounded-full bg-fill-26 hover:bg-fill-32");

export function KeyboardMenu() {
  const levels = () => Array.from({ length: (keyboard()?.most ?? 0) + 1 }, (_, index) => index);
  return (
    <ToggleMenu icon="keyboard-brightness" title={t("backlight-title")} on={() => (keyboard()?.level ?? 0) > 0}>
      <view class="flex items-center gap-1.5 px-2.5">
        <For each={levels} by={(index) => index}>
          {(index) => (
            <view style={() => (keyboard()?.level === index() ? levelOn : level)} onClick={() => act("backlight", { level: index() })}>
              <view class="text-[13px] text-ink">{() => (index() === 0 ? t("backlight-off") : String(index()))}</view>
            </view>
          )}
        </For>
      </view>
    </ToggleMenu>
  );
}

