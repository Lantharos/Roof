import type { Color } from "@lantharos/adler";

const ink = (light: number, dark: number = light): Color => ({ light: hex("#1b1b1f", light), dark: hex("#ffffff", dark) });
const fill = (alpha: number): Color => ink(alpha * 0.7, alpha);
const field = (light: number, dark: number): Color => ({ light: hex("#1b1b1f", light * 0.7), dark: hex("#000000", dark) });

function hex(base: string, alpha: number): string {
  return base + Math.round(alpha * 255).toString(16).padStart(2, "0");
}

export const palette = {
  ink: ink(1),
  quiet: ink(0.65, 0.72),
  muted: ink(0.7),
  subtle: ink(0.72),
  dot: ink(0.6),
  hover: fill(0.1),
  plate: fill(0.15),
  pressed: fill(0.15),
  focus: fill(0.17),
  tile: fill(0.12),
  "tile-pressed": fill(0.2),
  row: fill(0.09),
  field: field(0.13, 0.3),
  "field-hover": field(0.18, 0.38),
  "field-pressed": field(0.26, 0.5),
  paper: { light: "#ffffff", dark: "#15171a" },
  glass: { light: "#fafafc57", dark: "#00000000" },
  "glass-deep": { light: "#fafafc85", dark: "#1414184d" },
  scrim: { light: "#f6f6f93d", dark: "#0a0a0e47" },
  "power-pressed": fill(0.24),
  "power-checked": fill(0.14),
  action: fill(0.12),
  button: fill(0.08),
  "button-hover": fill(0.14),
  "button-pressed": fill(0.25),
  check: fill(0.08),
  "check-hover": fill(0.16),
  "check-border": fill(0.22),
  checked: fill(0.22),
  "checked-hover": fill(0.28),
  warning: { light: "#9c6e03", dark: "#cd9309" },
  "warning-wash": { light: "#9c6e031a", dark: "#cd93091a" },
  lightbox: "#00000045",
  "action-pressed": fill(0.2),
  "menu-ink": ink(0.86),
  "menu-hover": fill(0.16),
  "menu-pressed": fill(0.24),
  "menu-line": fill(0.12),
  bar: { light: "#eeeeee", dark: "#131313" },
  "bar-ink": { light: "#1b1b1b", dark: "#e2e2e2" },
  "bar-quiet": { light: "#777777", dark: "#919191" },
  "bar-faint": { light: "#777777b3", dark: "#919191b3" },
  "bar-hover": { light: "#1b1b1b11", dark: "#e2e2e211" },
} satisfies Record<string, Color>;
