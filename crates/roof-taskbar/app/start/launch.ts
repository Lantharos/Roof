import { launch, spawn, type AppInfo, type GivenFiles } from "@lantharos/adler";

import { closeStart, type SessionAction } from "./state.ts";

export function open(entry: AppInfo) {
  launch(entry.id);
  closeStart();
}

export function entryFile(entry: AppInfo): (() => GivenFiles) | undefined {
  if (!entry.file) return undefined;
  return () => ({ uris: [entry.file], icon: entry.icon || undefined });
}

const LOCK = ["busctl", "--user", "call", "org.gnome.ScreenSaver", "/org/gnome/ScreenSaver", "org.gnome.ScreenSaver", "Lock"];

export function lockScreen() {
  spawn(...LOCK);
}

export const SESSION_ACTIONS: { action: SessionAction; icon: string; label: string; availability: string }[] = [
  { action: "lock", icon: "system-lock-screen", label: "Lock", availability: "can-lock-screen" },
  { action: "suspend", icon: "weather-clear-night", label: "Sleep", availability: "can-suspend" },
  { action: "logout", icon: "system-log-out", label: "Sign out…", availability: "can-logout" },
  { action: "restart", icon: "system-reboot", label: "Restart…", availability: "can-restart" },
  { action: "poweroff", icon: "system-shutdown", label: "Power off…", availability: "can-power-off" },
];

const COMMANDS: Record<SessionAction, string[]> = {
  lock: LOCK,
  suspend: ["systemctl", "suspend"],
  logout: ["roof-session", "logout"],
  restart: ["roof-session", "restart"],
  poweroff: ["roof-session", "shutdown"],
};

export function runSession(action: SessionAction) {
  spawn(...COMMANDS[action]);
  closeStart();
}
