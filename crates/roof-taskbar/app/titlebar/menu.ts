import { controlToplevel, type Toplevel } from "@lantharos/adler";

import type { MenuEntry } from "../../../../app/menu/entries.ts";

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
    "separator",
    { label: "Close", run: () => controlToplevel(window.id, "close") },
  ];
}
