import { app, appRunning, type AppInfo } from "@lantharos/adler/shell";

import type { Launcher } from "../feeds.ts";

function installed(launcher: Launcher): AppInfo | null {
  const id = "app" in launcher ? launcher.app : appRunning(launcher.program);
  if (!id) return null;
  const info = app(id);
  return info.file ? info : null;
}

/** The app that asked for the change: the nearest launcher that is one, else the process itself. */
export function askingApp(launchers: Launcher[]): AppInfo | null {
  for (const launcher of launchers) {
    const found = installed(launcher);
    if (found) return found;
  }
  return null;
}
