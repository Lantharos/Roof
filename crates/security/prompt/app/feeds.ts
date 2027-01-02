import { feed } from "@lantharos/adler/shell";

import type { Look } from "../../../../app/look/scheme.ts";
import type { KeyringPrompt } from "./keyring/request.ts";
import type { PrintDetails } from "./print/printers.ts";

export interface ShortcutsPrompt {
  kind: "shortcuts";
  appId: string;
  title: string;
}

export interface BindShortcutsPrompt {
  kind: "bind-shortcuts";
  appId: string;
  shortcuts: { description: string; keys: string }[];
}

export interface RecordedShortcut {
  id: string;
  description: string;
  accelerators: string[];
}

export interface RecordShortcutsPrompt {
  kind: "record-shortcuts";
  appId: string;
  shortcuts: RecordedShortcut[];
  unavailable: string[];
}

export interface CapturePrompt {
  kind: "capture";
  purpose: "screenshot" | "screencast" | "remote";
  appId: string;
  displays: boolean;
  windows: boolean;
  multiple: boolean;
  devices: number;
  clipboard: boolean;
  remember: boolean | null;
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
  choices: AccessChoice[];
}

export interface AccessChoice {
  id: string;
  label: string;
  checked: boolean;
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

export interface WindowCapturePrompt {
  kind: "window-capture";
  appId: string;
}

export interface TandemPrompt {
  kind: "tandem";
  app: string;
  level: "private" | "see" | "use" | "window";
  window?: string;
}

export interface DrivePrompt {
  kind: "drive";
  appId: string;
  label: string;
  size: number;
}

export interface LocationPrompt {
  kind: "location";
  appId: string;
  reason: string;
}

export interface FirewallPrompt {
  kind: "firewall";
  listener: "app" | "program";
  id: string;
}

export interface Loupe {
  grid: string[];
  color: string;
}


export type Prompt =
  | import("./permissions/mount.tsx").MountPrompt
  | import("./portal/launcher.tsx").LauncherPrompt
  | { kind: "administrator"; kiosk: boolean }
  | import("./review.tsx").ReviewPrompt
  | import("./permissions/credentials.tsx").CredentialsPrompt
  | ShortcutsPrompt
  | BindShortcutsPrompt
  | RecordShortcutsPrompt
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
  | CrashPrompt
  | WindowCapturePrompt
  | TandemPrompt
  | DrivePrompt
  | LocationPrompt
  | FirewallPrompt;

export type Desktop = Look;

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
