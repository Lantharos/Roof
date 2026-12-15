import type { Child } from "@lantharos/adler";

import { battery, desktop, network } from "../feeds.ts";
import { lockScreen } from "../start/launch.ts";
import { BluetoothMenu } from "./pages/bluetooth.tsx";
import { signal, WifiMenu, WiredMenu } from "./pages/network.tsx";
import { awake, AwakeMenu, awakeSubtitle, KeyboardMenu, keepAwake, PowerMenu, profileIcon, profileName } from "./pages/power.tsx";
import { act, bluez, keyboard, openSettings, profiles, wifi, writeSetting } from "./state.ts";

export interface TileSpec {
  id: string;
  name: string;
  icon: () => string;
  title: () => string;
  subtitle: () => string;
  checked: () => boolean;
  shown: () => boolean;
  press: () => void;
  menu?: () => Child;
  settings?: string;
}

const onOff = (on: boolean) => (on ? "On" : "Off");

function networkTile(): TileSpec {
  const wireless = () => wifi()?.available ?? false;
  return {
    id: "network-0",
    name: "Network",
    icon: () => {
      if (!wireless()) return "network-wired";
      if (!wifi()?.enabled) return "network-wireless-disabled";
      return wifi()?.ssid ? signal(wifi()?.strength ?? 0) : "network-wireless-offline";
    },
    title: () => (wireless() ? "Wi-Fi" : "Wired"),
    subtitle: () => {
      if (!wireless()) return network()?.kind === "wired" ? "On" : "Off";
      if (wifi()?.connecting) return "Connecting";
      return wifi()?.ssid ?? onOff(wifi()?.enabled ?? false);
    },
    checked: () => (wireless() ? (wifi()?.enabled ?? false) : network()?.kind === "wired"),
    shown: () => true,
    press: () => wireless() && act("wifi", { on: !wifi()?.enabled }),
    menu: () => (wireless() ? <WifiMenu /> : <WiredMenu />),
    settings: "network",
  };
}

function bluetoothTile(): TileSpec {
  const connected = () => (bluez()?.devices ?? []).filter((device) => device.connected);
  return {
    id: "bluetooth-0",
    name: "Bluetooth",
    icon: () => (bluez()?.powered ? "bluetooth-active" : "bluetooth-disabled"),
    title: () => "Bluetooth",
    subtitle: () => {
      const linked = connected();
      if (!bluez()?.powered) return "Off";
      return linked.length === 1 ? linked[0]!.name : linked.length > 1 ? `${linked.length} devices` : "On";
    },
    checked: () => bluez()?.powered ?? false,
    shown: () => bluez()?.available ?? false,
    press: () => act("bluetooth", { on: !bluez()?.powered }),
    menu: () => <BluetoothMenu />,
    settings: "bluetooth",
  };
}

function batterySubtitle(): string {
  const state = battery();
  if (!state?.present) return "";
  if (state.charging) return state.percent >= 100 ? "Full" : "Charging";
  return "On battery";
}

export function tileSpecs(): TileSpec[] {
  return [
    networkTile(),
    bluetoothTile(),
    {
      id: "power-0",
      name: "Power mode",
      icon: () => profileIcon(profiles()?.active),
      title: () => "Power mode",
      subtitle: () => profileName(profiles()?.active),
      checked: () => (profiles()?.active ?? "balanced") !== "balanced",
      shown: () => (profiles()?.profiles.length ?? 0) > 0,
      press: () => act("profile", { profile: profiles()?.active === "balanced" ? "power-saver" : "balanced" }),
      menu: () => <PowerMenu />,
      settings: "power",
    },
    {
      id: "keep-awake-0",
      name: "Keep awake",
      icon: () => "view-reveal",
      title: () => "Keep awake",
      subtitle: awakeSubtitle,
      checked: awake,
      shown: () => true,
      press: () => keepAwake(awake() ? null : 0),
      menu: () => <AwakeMenu />,
      settings: "power",
    },
    {
      id: "dark-style-0",
      name: "Dark style",
      icon: () => "weather-clear-night",
      title: () => "Dark style",
      subtitle: () => onOff(desktop()?.dark ?? false),
      checked: () => desktop()?.dark ?? false,
      shown: () => true,
      press: () => writeSetting("/org/gnome/desktop/interface/color-scheme", desktop()?.dark ? "'default'" : "'prefer-dark'"),
      settings: "appearance",
    },
    {
      id: "do-not-disturb-0",
      name: "Do Not Disturb",
      icon: () => "notifications-disabled",
      title: () => "Do Not Disturb",
      subtitle: () => onOff(desktop()?.showBanners === false),
      checked: () => desktop()?.showBanners === false,
      shown: () => true,
      press: () => writeSetting("/org/gnome/desktop/notifications/show-banners", desktop()?.showBanners === false ? "true" : "false"),
      settings: "privacy",
    },
    {
      id: "keyboard-0",
      name: "Keyboard backlight",
      icon: () => "keyboard-brightness",
      title: () => "Keyboard backlight",
      subtitle: () => onOff((keyboard()?.level ?? 0) > 0),
      checked: () => (keyboard()?.level ?? 0) > 0,
      shown: () => keyboard()?.available ?? false,
      press: () => act("backlight", { level: (keyboard()?.level ?? 0) > 0 ? 0 : (keyboard()?.most ?? 1) }),
      menu: () => <KeyboardMenu />,
      settings: "power",
    },
    {
      id: "battery",
      name: "Battery",
      icon: () => (battery()?.charging ? "battery-good-charging" : "battery-good"),
      title: () => `${Math.round(battery()?.percent ?? 0)}%`,
      subtitle: batterySubtitle,
      checked: () => false,
      shown: () => battery()?.present ?? false,
      press: () => openSettings("power"),
      settings: "power",
    },
    {
      id: "settings",
      name: "Settings",
      icon: () => "emblem-system",
      title: () => "Settings",
      subtitle: () => "",
      checked: () => false,
      shown: () => true,
      press: () => openSettings(),
    },
    {
      id: "lock",
      name: "Lock",
      icon: () => "system-lock-screen",
      title: () => "Lock",
      subtitle: () => "",
      checked: () => false,
      shown: () => true,
      press: lockScreen,
      settings: "privacy",
    },
  ];
}
