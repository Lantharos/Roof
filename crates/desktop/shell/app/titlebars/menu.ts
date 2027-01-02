import { controlToplevel, post, type Toplevel } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { desktop } from "../feeds.ts";
import { writeSetting } from "../panels/quick/state.ts";
import { placeEntries } from "./places.ts";

const ENLARGED_APPS = "/com/lantharos/luft/x11-upscaled-apps";
const SEE_THROUGH_APPS = "/com/lantharos/luft/see-through-apps";

const list = (ids: string[]) => `[${ids.map((id) => `'${id}'`).join(", ")}]`;

function toggled(apps: string[], app: string, on: boolean) {
  return list(on ? apps.filter((chosen) => chosen !== app) : [...apps, app]);
}

function toggleEnlarged(window: Toplevel) {
  writeSetting(ENLARGED_APPS, toggled(desktop()?.enlargedApps ?? [], window.appId, window.enlarged));
}

function seeThroughEntries(window: Toplevel): MenuEntry[] {
  if (!window.appId) return [];
  const entry = `${window.appId}.desktop`;
  const apps = desktop()?.seeThroughApps ?? [];
  const on = apps.includes(entry);
  return [{ label: t("title-bar-menu-see-through"), checked: on, run: () => writeSetting(SEE_THROUGH_APPS, toggled(apps, entry, on)) }];
}

export function windowMenu(window: Toplevel): MenuEntry[] {
  return [
    { label: t("title-bar-menu-screenshot"), run: () => post("screenshot", { do: "snap", window: window.identifier }) },
    { label: t("title-bar-menu-move"), enabled: !window.maximized && !window.fullscreen, run: () => controlToplevel(window.id, "move") },
    { label: t("title-bar-menu-resize"), enabled: window.tileable && !window.maximized && !window.fullscreen, run: () => controlToplevel(window.id, "resize") },
    { label: t("title-bar-menu-hide"), run: () => controlToplevel(window.id, "minimize") },
    { label: window.maximized ? t("title-bar-menu-restore") : t("title-bar-menu-maximize"), run: () => controlToplevel(window.id, window.maximized ? "unmaximize" : "maximize") },
    {
      label: t("title-bar-menu-always-on-top"),
      checked: window.alwaysOnTop,
      enabled: !window.maximized,
      run: () => controlToplevel(window.id, window.alwaysOnTop ? "notAlwaysOnTop" : "alwaysOnTop"),
    },
    ...(window.x11 ? [{ label: t("title-bar-menu-enlarge"), checked: window.enlarged, run: () => toggleEnlarged(window) }] : []),
    ...seeThroughEntries(window),
    ...placeEntries(window),
    "separator",
    { label: t("title-bar-menu-close"), run: () => controlToplevel(window.id, "close") },
  ];
}
