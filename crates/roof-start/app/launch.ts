import { launch, quit, spawn, type AppInfo } from "@lantharos/adler";

import type { SessionAction } from "./state.ts";

export function open(entry: AppInfo) {
  launch(entry.id);
  quit();
}

const COMMANDS: Record<SessionAction, string[]> = {
  lock: ["loginctl", "lock-session"],
  suspend: ["systemctl", "suspend"],
  logout: ["loginctl", "terminate-session", "self"],
  restart: ["systemctl", "reboot"],
  poweroff: ["systemctl", "poweroff"],
};

export function run(action: SessionAction) {
  spawn(...COMMANDS[action]);
  quit();
}
