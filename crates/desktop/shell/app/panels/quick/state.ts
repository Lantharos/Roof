import { createMemo, open } from "@lantharos/adler";
import { feed, post, spawn } from "@lantharos/adler/shell";

export interface Network {
  ssid: string;
  strength: number;
  enterprise: boolean;
  path: string;
  active: boolean;
}

export interface Wifi {
  available: boolean;
  enabled?: boolean;
  connecting?: boolean;
  ssid?: string | null;
  strength?: number | null;
  networks?: Network[];
}

export interface Device {
  path: string;
  name: string;
  icon: string;
  connected: boolean;
}

export interface Bluez {
  available: boolean;
  powered?: boolean;
  devices?: Device[];
}

export interface Profiles {
  active: string | null;
  profiles: string[];
}

export interface Keyboard {
  available: boolean;
  level: number;
  steps: number;
}

export interface NightLight {
  available: boolean;
  enabled?: boolean;
  active?: boolean;
  paused?: boolean;
  from?: number;
  to?: number;
}

export interface Sink {
  name: string;
  description: string;
  percent: number;
  muted: boolean;
}

export interface Audio {
  output: string;
  input: string;
  outputs: Sink[];
  inputs: Sink[];
}

export const bluetoothSwitch = feed<boolean>("bluetooth-switch");
export const radios = feed<boolean>("radios");
export const accelerometer = feed<boolean>("accelerometer");
export const brightness = feed<{ level: number | null; displays: { output: string; level: number }[] }>("brightness");
export type LinkKind = "wired" | "phone" | "mobile" | "tether";
export interface Ethernet {
  kind: LinkKind;
  path: string;
  name: string;
  active: boolean;
  connecting: boolean;
}

const devices = feed<Ethernet[]>("wired");
export const connections = (kind: LinkKind) => devices()?.filter(item => item.kind === kind) ?? [];
export const wired = createMemo(() => connections("wired"));
export const vpn = feed<{ path: string; name: string; active: string | null; connecting: boolean }[]>("vpn");
export const wifi = feed<Wifi>("wifi");
export const bluez = feed<Bluez>("bluez");
export const profiles = feed<Profiles>("profiles");
export const keyboard = feed<Keyboard>("keyboard");
export const audio = feed<Audio>("audio");
export const nightLight = feed<NightLight>("nightLight");

export function act(action: string, details: Record<string, unknown> = {}) {
  post("quick", { action, ...details });
}

export function writeSetting(key: string, value: string) {
  spawn("dconf", "write", key, value);
}

export function openSettings(page = "") {
  open(`luft-settings:${page}`);
}
