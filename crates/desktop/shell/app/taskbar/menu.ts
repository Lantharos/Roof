import { available, openWidgets } from "../extensions/widgets/picker.tsx";
import { app, apps, launch } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { openSettings } from "../panels/quick/state.ts";
import { toggleDesktop } from "./hiding/peek.ts";

const BAROMETER = "com.lantharos.barometer";

function systemMonitor(): string | undefined {
  if (app(BAROMETER).launchable) return BAROMETER;
  return apps().find((entry) => entry.launchable && entry.categories.includes("System") && entry.categories.includes("Monitor"))?.id;
}

export function taskbarMenu(output: number): MenuEntry[] {
  const monitor = systemMonitor();
  return [
    { label: t("taskbar-show-desktop"), run: toggleDesktop },
    ...(available() ? [{ label: t("widgets-add"), run: () => openWidgets(output) }] : []),
    ...(monitor ? [{ label: t("taskbar-system-monitor"), run: () => launch(monitor) }] : []),
    { label: t("taskbar-settings"), run: () => openSettings("appearance/taskbar") },
  ];
}
