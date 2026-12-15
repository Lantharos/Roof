import { controlToplevel, type Toplevel } from "@lantharos/adler";

import type { MenuEntry } from "../../../../app/menu/entries.ts";
import { desktop } from "../feeds.ts";
import { writeSetting } from "../quick/state.ts";

const ENLARGED_APPS = "/com/lantharos/kestrel/x11-upscaled-apps";

const list = (ids: string[]) => `[${ids.map((id) => `'${id}'`).join(", ")}]`;

function toggleEnlarged(window: Toplevel) {
  const apps = desktop()?.enlargedApps ?? [];
  const next = window.enlarged ? apps.filter((app) => app !== window.appId) : [...apps, window.appId];
  writeSetting(ENLARGED_APPS, list(next));
}

export function windowMenu(window: Toplevel): MenuEntry[] {
  return [
    { label: "Hide", run: () => controlToplevel(window.id, "minimize") },
    { label: window.maximized ? "Restore" : "Maximize", run: () => controlToplevel(window.id, "maximize") },
    {
      label: "Always on top",
      checked: window.alwaysOnTop,
      enabled: !window.maximized,
      run: () => controlToplevel(window.id, window.alwaysOnTop ? "notAlwaysOnTop" : "alwaysOnTop"),
    },
    ...(window.x11 ? [{ label: "Enlarge", checked: window.enlarged, run: () => toggleEnlarged(window) }] : []),
    "separator",
    { label: "Close", run: () => controlToplevel(window.id, "close") },
  ];
}
