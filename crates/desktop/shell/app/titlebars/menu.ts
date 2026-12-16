import { controlToplevel, type Toplevel } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { desktop } from "../feeds.ts";
import { writeSetting } from "../panels/quick/state.ts";

const ENLARGED_APPS = "/com/lantharos/kestrel/x11-upscaled-apps";

const list = (ids: string[]) => `[${ids.map((id) => `'${id}'`).join(", ")}]`;

function toggleEnlarged(window: Toplevel) {
  const apps = desktop()?.enlargedApps ?? [];
  const next = window.enlarged ? apps.filter((app) => app !== window.appId) : [...apps, window.appId];
  writeSetting(ENLARGED_APPS, list(next));
}

export function windowMenu(window: Toplevel): MenuEntry[] {
  return [
    { label: t("title-bar-menu-hide"), run: () => controlToplevel(window.id, "minimize") },
    { label: window.maximized ? t("title-bar-menu-restore") : t("title-bar-menu-maximize"), run: () => controlToplevel(window.id, "maximize") },
    {
      label: t("title-bar-menu-always-on-top"),
      checked: window.alwaysOnTop,
      enabled: !window.maximized,
      run: () => controlToplevel(window.id, window.alwaysOnTop ? "notAlwaysOnTop" : "alwaysOnTop"),
    },
    ...(window.x11 ? [{ label: t("title-bar-menu-enlarge"), checked: window.enlarged, run: () => toggleEnlarged(window) }] : []),
    "separator",
    { label: t("title-bar-menu-close"), run: () => controlToplevel(window.id, "close") },
  ];
}
