import { app, apps, launch } from "@lantharos/adler";

import type { MenuEntry } from "../../../../app/menu/entries.ts";
import { openSettings } from "../quick/state.ts";
import { toggleDesktop } from "./hiding/peek.ts";

const BAROMETER = "com.lantharos.barometer";

function systemMonitor(): string | undefined {
  if (app(BAROMETER).launchable) return BAROMETER;
  return apps().find((entry) => entry.launchable && entry.categories.includes("System") && entry.categories.includes("Monitor"))?.id;
}

export function taskbarMenu(): MenuEntry[] {
  const monitor = systemMonitor();
  return [
    { label: "Show desktop", run: toggleDesktop },
    ...(monitor ? [{ label: "System monitor", run: () => launch(monitor) }] : []),
    { label: "Customise taskbar", run: () => openSettings("appearance/taskbar") },
  ];
}
