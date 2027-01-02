import { type Child } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import { airplane, battery, desktop } from "../../feeds.ts";
import { lockScreen } from "../../start/launch.ts";
import { networkExtras } from "./pages/connections.tsx";
import { BluetoothMenu } from "./pages/bluetooth.tsx";
import { signal, toggleWired, WifiMenu, WiredMenu } from "./pages/network.tsx";
import { NightLightMenu, nightLightOn, nightLightSubtitle, toggleNightLight } from "./pages/night-light.tsx";
import { toggleProfile, awake, AwakeMenu, awakeSubtitle, KeyboardMenu, keepAwake, PowerMenu, profileIcon, profileName } from "./pages/power.tsx";
import { accelerometer, radios, act, bluetoothSwitch, bluez, keyboard, nightLight, openSettings, profiles, wifi, wired, writeSetting } from "./state.ts";

export interface TileSpec {
  id: string;
  name: () => string;
  icon: () => string;
  title: () => string;
  subtitle: () => string;
  checked: () => boolean;
  shown: () => boolean;
  press: () => void;
  menu?: () => Child;
  settings?: string;
}

const onOff = (on: boolean) => (on ? t("quick-settings-on") : t("quick-settings-off"));

function networkTile(): TileSpec {
  return {
    id: "network-0",
    name: () => t("network-menu-wifi"),
    icon: () => {
      if (!wifi()?.enabled) return "network-wireless-disabled";
      return wifi()?.ssid ? signal(wifi()?.strength ?? 0) : "network-wireless-offline";
    },
    title: () => t("network-menu-wifi"),
    subtitle: () => {
      if (wifi()?.connecting) return t("quick-settings-connecting");
      return wifi()?.ssid ?? onOff(wifi()?.enabled ?? false);
    },
    checked: () => wifi()?.enabled ?? false,
    shown: () => wifi()?.available ?? false,
    press: () => act("wifi", { on: !wifi()?.enabled }),
    menu: () => <WifiMenu />,
    settings: "network/wifi",
  };
}

function wiredTile(): TileSpec {
  const active = () => wired()?.some((device) => device.active) ?? false;
  return {
    id: "wired-0",
    name: () => t("network-device-wired"),
    icon: () => active() ? "network-wired" : "network-wired-disconnected",
    title: () => t("network-device-wired"),
    subtitle: () => wired()?.some((device) => device.connecting) ? t("quick-settings-connecting") : onOff(active()),
    checked: active,
    shown: () => !!wired()?.length,
    press: () => toggleWired(),
    menu: () => <WiredMenu />,
    settings: "network",
  };
}

function bluetoothTile(): TileSpec {
  const connected = () => (bluez()?.devices ?? []).filter((device) => device.connected);
  return {
    id: "bluetooth-0",
    name: () => t("bluetooth-title"),
    icon: () => (bluez()?.powered ? "bluetooth-active" : "bluetooth-disabled"),
    title: () => t("bluetooth-title"),
    subtitle: () => {
      const linked = connected();
      if (!bluez()?.powered) return onOff(false);
      return linked.length === 1 ? linked[0]!.name : linked.length > 1 ? t("quick-settings-devices", { count: linked.length }) : onOff(true);
    },
    checked: () => bluez()?.powered ?? false,
    shown: () => bluetoothSwitch() ?? false,
    press: () => act("bluetooth", { on: !bluez()?.powered }),
    menu: () => <BluetoothMenu />,
    settings: "bluetooth",
  };
}

function batterySubtitle(): string {
  const state = battery();
  if (!state?.present) return "";
  if (state.state === 4) return t("quick-settings-battery-full-short");
  if (state.state !== 1 && state.state !== 2) return t("quick-settings-battery-plugged-in");
  if (state.seconds <= 0) return t(state.charging ? "quick-settings-battery-charging" : "quick-settings-battery-discharging");
  const minutes = Math.max(1, Math.round(state.seconds / 60));
  const parts = [];
  if (minutes >= 60) parts.push(t("quick-battery-hours", { hours: Math.floor(minutes / 60) }));
  if (minutes % 60) parts.push(t("quick-battery-minutes", { minutes: minutes % 60 }));
  return t(state.charging ? "quick-settings-battery-until-full" : "quick-settings-battery-left", { duration: parts.join(" ") });
}

export function tileSpecs(screenshot: () => void): TileSpec[] {
  return [
    networkTile(),
    wiredTile(),
    ...networkExtras(),
    bluetoothTile(),
    {
      id: "airplane-0",
      name: () => t("airplane-mode-title"),
      icon: () => "airplane-mode",
      title: () => t("airplane-mode-title"),
      subtitle: () => onOff(airplane() ?? false),
      checked: () => airplane() ?? false,
      shown: () => radios() ?? false,
      press: () => post("key", { name: "rfkill" }),
      settings: "network",
    },
    {
      id: "power-0",
      name: () => t("power-profile-title"),
      icon: () => profileIcon(profiles()?.active),
      title: () => t("power-profile-title"),
      subtitle: () => profileName(profiles()?.active),
      checked: () => (profiles()?.active ?? "balanced") !== "balanced",
      shown: () => (profiles()?.profiles.length ?? 0) > 0,
      press: toggleProfile,
      menu: () => <PowerMenu />,
      settings: "power",
    },
    {
      id: "keep-awake-0",
      name: () => t("caffeine-title"),
      icon: () => "view-reveal",
      title: () => t("caffeine-title"),
      subtitle: awakeSubtitle,
      checked: awake,
      shown: () => true,
      press: () => keepAwake(awake() ? null : 0),
      menu: () => <AwakeMenu />,
      settings: "power",
    },
    {
      id: "night-light-0",
      name: () => t("night-light-title"),
      icon: () => "night-light",
      title: () => t("night-light-title"),
      subtitle: nightLightSubtitle,
      checked: nightLightOn,
      shown: () => nightLight()?.available ?? false,
      press: toggleNightLight,
      menu: () => <NightLightMenu />,
      settings: "display",
    },
    {
      id: "dark-style-0",
      name: () => t("dark-style-title"),
      icon: () => "weather-clear-night",
      title: () => t("dark-style-title"),
      subtitle: () => onOff(desktop()?.dark ?? false),
      checked: () => desktop()?.dark ?? false,
      shown: () => true,
      press: () => writeSetting("/org/gnome/desktop/interface/color-scheme", desktop()?.dark ? "'default'" : "'prefer-dark'"),
      settings: "appearance",
    },
    {
      id: "do-not-disturb-0",
      name: () => t("do-not-disturb-title"),
      icon: () => "notifications-disabled",
      title: () => t("do-not-disturb-title"),
      subtitle: () => onOff(desktop()?.showBanners === false),
      checked: () => desktop()?.showBanners === false,
      shown: () => true,
      press: () => writeSetting("/org/gnome/desktop/notifications/show-banners", desktop()?.showBanners === false ? "true" : "false"),
      settings: "privacy",
    },
    {
      id: "keyboard-0",
      name: () => t("backlight-title"),
      icon: () => "keyboard-brightness",
      title: () => t("backlight-title"),
      subtitle: () => onOff((keyboard()?.level ?? 0) > 0),
      checked: () => (keyboard()?.level ?? 0) > 0,
      shown: () => keyboard()?.available ?? false,
      press: () => act("backlight", { level: (keyboard()?.level ?? 0) > 0 ? 0 : 100 }),
      menu: () => <KeyboardMenu />,
      settings: "power",
    },
    {
      id: "rotation-0",
      name: () => t("auto-rotate-title"),
      icon: () => desktop()?.orientationLocked ? "rotation-locked" : "rotation-allowed",
      title: () => t("auto-rotate-title"),
      subtitle: () => onOff(!desktop()?.orientationLocked),
      checked: () => !desktop()?.orientationLocked,
      shown: () => accelerometer() ?? false,
      press: () => writeSetting("/com/lantharos/luft/touchscreen/orientation-lock", desktop()?.orientationLocked ? "false" : "true"),
      settings: "display",
    },
    {
      id: "screenshot",
      name: () => t("quick-settings-screenshot"),
      icon: () => "camera-photo",
      title: () => t("quick-settings-screenshot"),
      subtitle: () => desktop()?.keys.screenshotUi[0] ?? "",
      checked: () => false,
      shown: () => true,
      press: screenshot,
    },
    {
      id: "battery",
      name: () => t("quick-settings-battery"),
      icon: () => (battery()?.charging ? "battery-good-charging" : "battery-good"),
      title: () => t("quick-settings-battery-level", { percent: `${Math.round(battery()?.percent ?? 0)}%` }),
      subtitle: batterySubtitle,
      checked: () => false,
      shown: () => battery()?.present ?? false,
      press: () => openSettings("power"),
      settings: "power",
    },
    {
      id: "settings",
      name: () => t("quick-settings-settings"),
      icon: () => "emblem-system",
      title: () => t("quick-settings-settings"),
      subtitle: () => "",
      checked: () => false,
      shown: () => true,
      press: () => openSettings(),
    },
    {
      id: "lock",
      name: () => t("quick-settings-lock"),
      icon: () => "system-lock-screen",
      title: () => t("quick-settings-lock"),
      subtitle: () => "",
      checked: () => false,
      shown: () => true,
      press: lockScreen,
      settings: "privacy",
    },
  ];
}
