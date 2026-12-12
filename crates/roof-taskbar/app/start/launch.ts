import { launch, spawn, type AppInfo } from "@lantharos/adler";

import { closeStart, type SessionAction } from "./state.ts";

export function open(entry: AppInfo) {
  launch(entry.id);
  closeStart();
}

const COMMANDS: Record<SessionAction, string[]> = {
  lock: ["loginctl", "lock-session"],
  suspend: ["systemctl", "suspend"],
  logout: ["roof-session", "logout"],
  restart: ["roof-session", "restart"],
  poweroff: ["roof-session", "shutdown"],
};

export function run(action: SessionAction) {
  spawn(...COMMANDS[action]);
  closeStart();
}
