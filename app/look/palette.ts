import type { Color } from "@lantharos/adler";

const clearer = (alpha: number) => (alpha >= 0.5 ? 1 : alpha * 2);
const ink = (light: number, dark: number = light): Color => ({
  light: hex("#1b1b1f", light),
  dark: hex("#ffffff", dark),
  lightContrast: hex("#000000", clearer(light)),
  darkContrast: hex("#ffffff", clearer(dark)),
});
const fill = (alpha: number): Color => ({
  light: hex("#1b1b1f", alpha * 0.7),
  dark: hex("#ffffff", alpha),
  lightContrast: hex("#000000", alpha),
  darkContrast: hex("#ffffff", alpha * 1.4),
});
const field = (light: number, dark: number): Color => ({
  light: hex("#1b1b1f", light * 0.7),
  dark: hex("#000000", dark),
  lightContrast: hex("#000000", light),
  darkContrast: hex("#ffffff", light),
});
const solid = (light: string, dark: string): Color => ({ light, dark, lightContrast: "#ffffff", darkContrast: "#101113" });

function hex(base: string, alpha: number): string {
  return base + Math.round(alpha * 255).toString(16).padStart(2, "0");
}

const FILLS = [5, 6, 7, 8, 10, 12, 13, 14, 15, 16, 18, 19, 20, 24, 26, 28, 32, 34, 38] as const;
const fills = Object.fromEntries(FILLS.map((percent) => [`fill-${percent}`, fill(percent / 100)])) as Record<`fill-${(typeof FILLS)[number]}`, Color>;

export const palette = {
  success: { light: "#1f8f4e", dark: "#30c46c", lightContrast: "#0f6a35", darkContrast: "#5fe394" },
  ...fills,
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
  glass: solid("#fafafc57", "#00000000"),
  "glass-deep": solid("#fafafc85", "#1414184d"),
  scrim: { light: "#f6f6f93d", dark: "#0a0a0e47", lightContrast: "#f6f6f9d9", darkContrast: "#0a0a0ed9" },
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
  warning: { light: "#9c6e03", dark: "#cd9309", lightContrast: "#6f4d00", darkContrast: "#ffc94d" },
  "warning-wash": { light: "#9c6e031a", dark: "#cd93091a" },
  attention: "#ff96289e",
  lightbox: "#00000045",
  "action-pressed": fill(0.2),
  "menu-ink": ink(0.86),
  "menu-hover": fill(0.16),
  "menu-pressed": fill(0.24),
  "menu-line": fill(0.12),
  "ink-18": ink(0.18),
  "ink-30": ink(0.3),
  "ink-35": ink(0.35),
  "ink-40": ink(0.4),
  "ink-50": ink(0.5),
  "ink-55": ink(0.55),
  "ink-60": ink(0.6),
  "ink-62": ink(0.62),
  "ink-65": ink(0.65),
  "ink-72": ink(0.72),
  "ink-75": ink(0.75),
  "ink-78": ink(0.78),
  "ink-80": ink(0.8),
  "ink-82": ink(0.82),
  "ink-85": ink(0.85),
  "ink-94": ink(0.94),
  lifted: { light: "#ffffffb8", dark: "#ffffff33" },
  bubble: solid("#fafafcf0", "#1c1c20eb"),
  danger: "#e5484d",
  "danger-ink": { light: "#b01c27", dark: "#ffb9bb", lightContrast: "#8a0914", darkContrast: "#ffd3d4" },
  "danger-wash": { light: "#ffe0e1eb", dark: "#5e1b21eb", lightContrast: "#ffe9ea", darkContrast: "#430d12" },
  "danger-wash-hover": { light: "#ffd0d2eb", dark: "#75242beb", lightContrast: "#ffd9db", darkContrast: "#5c161c" },
  "sheet-dim": { light: "#19140a29", dark: "#00000057" },
  "frozen-dim": "#0000004d",
  "close-hover": "#ff646466",
  bar: { light: "#eeeeee", dark: "#131313" },
  "bar-ink": "#dddddd",
  "bar-quiet": "#bdbdbd",
  "bar-faint": "#ffffff70",
  "bar-button": "#ffffff1c",
  "bar-hover": "#ffffff30",
  "bar-close": "#fa726b",
  "bar-close-ink": "#221716",
} satisfies Record<string, Color>;

export const symbolicInk = (icon: string) => (icon.endsWith("-symbolic.svg") ? palette.ink : undefined);
