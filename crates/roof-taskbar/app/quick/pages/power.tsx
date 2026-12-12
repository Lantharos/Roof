import { after, createSignal, For, tw } from "@lantharos/adler";

import { desktop } from "../../feeds.ts";
import { MenuItem, MenuSeparator, PlainMenu, ToggleMenu } from "../menu.tsx";
import { act, keyboard, openSettings, profiles } from "../state.ts";

const PROFILE_NAMES: Record<string, string> = { "power-saver": "Power saver", balanced: "Balanced", performance: "Performance" };
const PROFILE_ICONS: Record<string, string> = {
  "power-saver": "power-profile-power-saver",
  balanced: "power-profile-balanced",
  performance: "power-profile-performance",
};
const DURATIONS: [number, string][] = [
  [0, "Until turned off"],
  [30, "30 minutes"],
  [60, "1 hour"],
  [120, "2 hours"],
];

export const profileName = (profile: string | null | undefined) => PROFILE_NAMES[profile ?? "balanced"] ?? profile ?? "";
export const profileIcon = (profile: string | null | undefined) => PROFILE_ICONS[profile ?? "balanced"] ?? "power-profile-balanced";

export function PowerMenu() {
  return (
    <ToggleMenu icon={profileIcon(profiles()?.active)} title="Power mode" on={() => profiles()?.active !== "balanced"}>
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
      <MenuItem label={() => "Power settings"} run={() => openSettings("power")} />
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
  if (until === undefined) return "Off";
  if (until === null) return "Until turned off";
  const time = new Date(until).toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour ?? false });
  return `Until ${time}`;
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
        <MenuItem ornament label={() => label} checked={() => chosen(minutes)} run={() => keepAwake(minutes)} />
      ))}
    </PlainMenu>
  );
}

const level = tw("size-9 flex items-center justify-center rounded-full bg-fill-8 hover:bg-fill-14");
const levelOn = tw("size-9 flex items-center justify-center rounded-full bg-fill-26 hover:bg-fill-32");

export function KeyboardMenu() {
  const levels = () => Array.from({ length: (keyboard()?.most ?? 0) + 1 }, (_, index) => index);
  return (
    <ToggleMenu icon="keyboard-brightness" title="Keyboard backlight" on={() => (keyboard()?.level ?? 0) > 0}>
      <view class="flex items-center gap-1.5 px-2.5">
        <For each={levels} by={(index) => index}>
          {(index) => (
            <view style={() => (keyboard()?.level === index() ? levelOn : level)} onClick={() => act("backlight", { level: index() })}>
              <view class="text-[13px] text-ink">{() => (index() === 0 ? "Off" : String(index()))}</view>
            </view>
          )}
        </For>
      </view>
    </ToggleMenu>
  );
}

