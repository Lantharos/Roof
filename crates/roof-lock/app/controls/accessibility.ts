import { spawn } from "@lantharos/adler";

import type { MenuEntry } from "../../../../app/menu/entries.ts";
import { accessibility, type Accessibility } from "../feeds.ts";

const LARGER_TEXT = 1.25;

const TOGGLES: { label: string; key: keyof Accessibility; schema: string; setting: string }[] = [
  { label: "Screen reader", key: "screenReader", schema: "org.gnome.desktop.a11y.applications", setting: "screen-reader-enabled" },
  { label: "Zoom", key: "zoom", schema: "org.gnome.desktop.a11y.applications", setting: "screen-magnifier-enabled" },
  { label: "On-screen keyboard", key: "keyboard", schema: "org.gnome.desktop.a11y.applications", setting: "screen-keyboard-enabled" },
  { label: "High contrast", key: "highContrast", schema: "org.gnome.desktop.a11y.interface", setting: "high-contrast" },
  { label: "Dwell click", key: "dwellClick", schema: "org.gnome.desktop.a11y.mouse", setting: "dwell-click-enabled" },
];

export function accessibilityEntries(): MenuEntry[] {
  const state = accessibility();
  const larger = state?.largerText ?? false;
  return [
    ...TOGGLES.map(({ label, key, schema, setting }) => {
      const enabled = state?.[key] ?? false;
      return { label, checked: enabled, run: () => spawn("gsettings", "set", schema, setting, String(!enabled)) };
    }),
    {
      label: "Larger text",
      checked: larger,
      run: () =>
        larger
          ? spawn("gsettings", "reset", "org.gnome.desktop.interface", "text-scaling-factor")
          : spawn("gsettings", "set", "org.gnome.desktop.interface", "text-scaling-factor", String(LARGER_TEXT)),
    },
  ];
}
