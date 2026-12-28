import { feed } from "@lantharos/adler";

import type { Battery } from "../../../../app/session/battery.ts";
import type { LayoutName } from "../../../../app/input/layouts.ts";
import type { FrostLook } from "../../../../app/look/frost.tsx";
import type { Look } from "../../../../app/look/scheme.ts";
import type { Bars } from "./taskbar/frame/model.ts";

export interface Folder {
  name: string;
  apps: string[];
}

export interface StartLayout {
  items: string[];
  folders: Record<string, Folder>;
}

export interface Desktop extends Look {
  pinned: string[];
  wallpaper: string | null;
  wallpaperFocus: [number, number] | null;
  lockLook: FrostLook;
  start: StartLayout | null;
  startPalette: boolean;
  pinNew: boolean;
  knownApps: string[];
  onlineLookups: boolean;
  emojiTone: string;
  emojiRecent: string[];
  webEngine: string;
  orientationLocked: boolean;
  naturalScroll: boolean;
  board: boolean;
  twelveHour: boolean;
  weekStart: "monday" | "sunday" | null;
  lastProfile: string;
  lockContent: boolean;
  showBanners: boolean;
  tileOrder: string[];
  tilesRemoved: string[];
  tilesCustomized: boolean;
  enlargedApps: string[];
  tiling: {
    mode: "off" | "tiling" | "scrolling";
    layout: "master" | "dwindle";
    gap: "none" | "small" | "medium" | "large";
    newWindows: string;
    floating: string[];
    keys: Record<string, string[]>;
  };
  seeThroughApps: string[];
  keys: Keys;
  layoutNames: LayoutName[];
  taskbar: TaskbarSettings;
}

export interface TaskbarSettings {
  shown: boolean;
  startButton: boolean;
  arrangement: [string, string[]][];
  bars: Bars;
  showPinned: boolean;
  displays: "all" | "primary";
  windowsPerDisplay: boolean;
  windowsPerWorkspace: boolean;
  badges: boolean;
  flash: boolean;
  roundedCorners: boolean;
  pureBlack: boolean;
  touchOff: string[];
  weekday: boolean;
  batteryPercentage: boolean;
  seconds: boolean;
}

export interface Keys {
  start: string[];
  focusNotification: string[];
  notifications: string[];
  quick: string[];
  search: string[];
  screenshotUi: string[];
  screenRecordingUi: string[];
  screenshotWindow: string[];
  screenshot: string[];
  clipboard: string[];
  emoji: string[];
  taskView: string[];
  cycleWindows: string[];
  cycleWindowsBackward: string[];
  cycleGroup: string[];
  cycleGroupBackward: string[];
  showDesktop: string[];
  switchMonitor: string[];
  switchPanels: string[];
  switchPanelsBackward: string[];
  systemMonitor: string[];
}

export interface Account {
  name: string;
  icon: string | null;
}

export interface Network {
  kind: "wireless" | "wired" | "mobile" | "connecting" | "offline";
  strength?: number;
}

export interface Sound {
  present: boolean;
  muted?: boolean;
  percent?: number;
}

export const locked = feed<boolean>("locked");
export const desktop = feed<Desktop>("desktop");
export const network = feed<Network>("network");
export const battery = feed<Battery>("battery");
export const sound = feed<Sound>("sound");
export const account = feed<Account>("account");
export const airplane = feed<boolean>("airplane");
export const bluetooth = feed<boolean>("bluetooth");

export interface TrayIcon {
  src: string;
  symbolic: boolean;
}

export interface TrayItem {
  id: string;
  title: string;
  icon: TrayIcon;
  menu: boolean;
  onlyMenu: boolean;
}

export type TrayEntry =
  | { separator: true }
  | { id: number; label: string; enabled: boolean; icon: TrayIcon | null; checked: boolean | null; children: TrayEntry[] | null };

export interface TrayMenu {
  id: string;
  entries: TrayEntry[];
}

export type TraySource = TrayItem | (Omit<TrayItem, "icon"> & { icon: { app: string } });
export const tray = feed<TraySource[]>("tray");
export const trayMenu = feed<TrayMenu | null>("trayMenu");

export type PrivacyUse = "camera" | "microphone" | "screen" | "control" | "windows" | "tandem" | "typing";

export interface PrivacyEntry {
  extensionControl?: number;
  app: string;
  name: string;
  verified: boolean;
  dictation: boolean;
  uses: PrivacyUse[];
  stops: string[];
}

export const privacy = feed<PrivacyEntry[]>("privacy");
