import { feed } from "@lantharos/adler";

import type { KeyringPrompt } from "./keyring/request.ts";
import type { PrintDetails } from "./print/printers.ts";

export interface ShortcutsPrompt {
  kind: "shortcuts";
  appId: string;
  title: string;
}

export interface CapturePrompt {
  kind: "capture";
  purpose: "screenshot" | "screencast" | "remote";
  appId: string;
  displays: boolean;
  windows: boolean;
  multiple: boolean;
}

export interface AccessPrompt {
  kind: "access";
  appId: string;
  title: string;
  subtitle: string;
  body: string;
  grant: string;
  deny: string;
  icon: string;
}

export interface Administrator {
  uid: number;
  user: string;
  name: string | null;
  icon: string | null;
  ways: string[];
  passwordless: boolean;
}

export type Launcher = { app: string } | { program: string };

export interface PolkitPrompt {
  kind: "polkit";
  message: string;
  icon: string;
  launchers: Launcher[];
  people: Administrator[];
  chosen: number;
  choosing: boolean;
}

export interface PickPrompt {
  kind: "pick";
}

export interface AccountPrompt {
  kind: "account";
  appId: string;
  reason: string;
}

export interface AppsPrompt {
  kind: "apps";
  choices: string[];
  lastChoice: string;
  name: string;
  type: string;
}

export interface Device {
  id: string;
  model: string;
  vendor: string;
  serial: string;
}

export interface UsbPrompt {
  kind: "usb";
  appId: string;
  devices: Device[];
}

export interface WallpaperPrompt {
  kind: "wallpaper";
  appId: string;
  picture: string;
}

export interface PrintPrompt {
  kind: "print";
  details: PrintDetails;
}

export interface TurnPagesPrompt {
  kind: "turn-pages";
  printer: string;
}

export interface CrashPrompt {
  kind: "crash";
  title: string;
  body: string;
}

export interface HeadsetPrompt {
  kind: "headset";
  choices: HeadsetChoice[];
}

export type HeadsetChoice = "headphones" | "headset" | "microphone";

export interface Loupe {
  grid: string[];
  color: string;
}

export type Prompt =
  | ShortcutsPrompt
  | KeyringPrompt
  | CapturePrompt
  | AccessPrompt
  | PolkitPrompt
  | PickPrompt
  | AccountPrompt
  | AppsPrompt
  | UsbPrompt
  | WallpaperPrompt
  | PrintPrompt
  | TurnPagesPrompt
  | HeadsetPrompt
  | CrashPrompt;

export interface Desktop {
  dark: boolean;
}

export interface Person {
  user: string;
  name: string;
  icon: string | null;
}

export const prompt = feed<Prompt>("prompt");
export const desktop = feed<Desktop>("desktop");
export const loupe = feed<Loupe>("loupe");
export const account = feed<Person>("account");
export const choices = feed<string[]>("choices");
export const preview = feed<string | null>("preview");
