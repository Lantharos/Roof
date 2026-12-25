import { openSettings } from "../panels/quick/state.ts";
import { available, openWidgets } from "../extensions/widgets/picker.tsx";
import { app, apps, launch } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { contextMenu } from "../../../../../app/menu/anchor.tsx";
import type { Slot } from "./dock/dock.tsx";
import { panelSide } from "../panels/frame/placement.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { allowed, unrestricted } from "../start/search/access.ts";
import { toggleDesktop } from "./hiding/peek.ts";

const BAROMETER = "com.lantharos.barometer";

function systemMonitor(): string | undefined {
  if (app(BAROMETER).launchable) return BAROMETER;
  return apps().find((entry) => entry.launchable && entry.categories.includes("System") && entry.categories.includes("Monitor"))?.id;
}

export function buttonMenu({ edge, metrics }: Slot, entries: () => MenuEntry[], prepare?: () => void) {
  const outset = (metrics.thickness - metrics.button) / 2;
  return contextMenu(entries, { side: panelSide(edge), outset }, prepare);
}

export function taskbarMenu(output: number): MenuEntry[] {
  const monitor = systemMonitor();
  return [
    { label: t("taskbar-show-desktop"), run: toggleDesktop },
    ...(unrestricted() && available() ? [{ label: t("widgets-add-menu"), run: () => openWidgets(output) }] : []),
    ...(monitor && allowed(monitor) ? [{ label: t("taskbar-system-monitor"), run: () => launch(monitor) }] : []),
    ...(unrestricted() ? [{ label: t("taskbar-settings"), run: () => openSettings("appearance/taskbar") }] : []),
  ];
}
