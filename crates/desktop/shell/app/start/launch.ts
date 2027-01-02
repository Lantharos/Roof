import { type GivenFiles } from "@lantharos/adler";
import { launch, spawn, type AppInfo } from "@lantharos/adler/shell";

import { appKey, recordLaunch } from "./search/history.ts";
import { closeStart, type SessionAction } from "./state.ts";

export const ACTIONS: { action: SessionAction; icon: string; label: string }[] = [
  { action: "lock", icon: "system-lock-screen", label: "quick-settings-lock" },
  { action: "suspend", icon: "weather-clear-night", label: "quick-settings-suspend" },
  { action: "logout", icon: "system-log-out", label: "quick-settings-log-out" },
  { action: "restart", icon: "system-reboot", label: "quick-settings-restart" },
  { action: "poweroff", icon: "system-shutdown", label: "quick-settings-power-off" },
];

export function open(entry: AppInfo) {
  recordLaunch(appKey(entry.id));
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

const SESSION_MANAGER = ["busctl", "--user", "call", "org.gnome.SessionManager", "/org/gnome/SessionManager", "org.gnome.SessionManager"];

const COMMANDS: Record<SessionAction, string[]> = {
  lock: LOCK,
  suspend: [...SESSION_MANAGER, "Suspend"],
  logout: [...SESSION_MANAGER, "Logout", "u", "0"],
  restart: [...SESSION_MANAGER, "Reboot"],
  poweroff: [...SESSION_MANAGER, "Shutdown"],
};

export function run(action: SessionAction) {
  spawn(...COMMANDS[action]);
  closeStart();
}
