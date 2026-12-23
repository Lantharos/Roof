import { createMemo, feed, type Color, type Scheme } from "@lantharos/adler";

import { palette } from "./palette.ts";

interface Appearance {
  accent: string;
  wallpaperAccent: string;
  light: Record<string, string>;
  dark: Record<string, string>;
}

type Rgb = [number, number, number];

export const appearance = feed<Appearance>("appearance");
const WHITE: Rgb = [255, 255, 255];
const INK: Rgb = [27, 27, 31];
const SOLID_TILE = [0.86, 0.92, 0.97];
const GLASSY_TILE = [0.42, 0.52, 0.6];
const FOCUS_ALPHA = 0.8;
const TASKBAR_ACCENT_ALPHA = 0.62;
const SOLID_TASKBAR: Color = { light: "#f3f3f5", dark: "#1b1b1f" };
const DARK_FOCUS_MIX = 0.6;
const CHECKED_ALPHA = 0.34;

const fromHex = (hex: string): Rgb => [1, 3, 5].map((offset) => parseInt(hex.slice(offset, offset + 2), 16)) as Rgb;
const toHex = (color: Rgb) => `#${color.map((channel) => Math.round(channel).toString(16).padStart(2, "0")).join("")}`;
const withAlpha = (hex: string, alpha: number) => hex.slice(0, 7) + Math.round(alpha * 255).toString(16).padStart(2, "0");
const toLinear = (channel: number) => {
  const value = channel / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
};
const luminance = ([red, green, blue]: Rgb) => 0.2126 * toLinear(red) + 0.7152 * toLinear(green) + 0.0722 * toLinear(blue);
const contrast = (first: Rgb, second: Rgb) => {
  const [lighter, darker] = [luminance(first), luminance(second)].sort((a, b) => b - a);
  return (lighter + 0.05) / (darker + 0.05);
};
const over = (color: Rgb, alpha: number, backdrop: Rgb) => color.map((channel, index) => channel * alpha + backdrop[index] * (1 - alpha)) as Rgb;

function readableOver(color: Rgb, alphas: number[], backdrop: Rgb): Rgb {
  const backgrounds = alphas.map((alpha) => over(color, alpha, backdrop));
  const worst = (ink: Rgb) => Math.min(...backgrounds.map((background) => contrast(background, ink)));
  return worst(WHITE) >= worst(INK) ? WHITE : INK;
}

const neutral = (look: Appearance) => look.accent === "#ffffff";

function solid(look: Appearance, scheme: Scheme) {
  return scheme === "dark" && neutral(look) ? look.dark : look.light;
}

function computeTile(look: Appearance, scheme: Scheme) {
  const dark = scheme === "dark";
  const fill = dark ? look.accent : look[scheme].primary;
  const alphas = dark && !neutral(look) ? GLASSY_TILE : SOLID_TILE;
  return { fill, alphas, ink: toHex(readableOver(fromHex(fill), alphas, fromHex(look[scheme].surface))) };
}

const tileCache = {
  light: createMemo(() => {
    const look = appearance();
    return look ? computeTile(look, "light") : undefined;
  }),
  dark: createMemo(() => {
    const look = appearance();
    return look ? computeTile(look, "dark") : undefined;
  }),
};

function tile(look: Appearance, scheme: Scheme) {
  return tileCache[scheme]() ?? computeTile(look, scheme);
}

function accented(pick: (look: Appearance, scheme: Scheme) => string, fallback: Color): Color {
  const plain = (scheme: Scheme) => (typeof fallback === "string" ? fallback : fallback[scheme]);
  const resolved = (scheme: Scheme) => {
    const look = appearance();
    return look ? pick(look, scheme) : plain(scheme);
  };
  return {
    get light() {
      return resolved("light");
    },
    get dark() {
      return resolved("dark");
    },
  };
}

export const accent = {
  primary: accented((look, scheme) => look[scheme].primary, palette.ink),
  button: accented((look, scheme) => withAlpha(solid(look, scheme).primary, 0.9), palette["fill-24"]),
  buttonHover: accented((look, scheme) => solid(look, scheme).primary, palette["fill-32"]),
  buttonPressed: accented((look, scheme) => solid(look, scheme).primary, palette["fill-34"]),
  onButton: accented((look, scheme) => solid(look, scheme).onPrimary, palette.ink),
  tile: accented((look, scheme) => {
    const resolved = tile(look, scheme);
    return withAlpha(resolved.fill, resolved.alphas[0]);
  }, palette["fill-26"]),
  tileHover: accented((look, scheme) => {
    const resolved = tile(look, scheme);
    return withAlpha(resolved.fill, resolved.alphas[1]);
  }, palette["fill-32"]),
  tilePressed: accented((look, scheme) => {
    const resolved = tile(look, scheme);
    return withAlpha(resolved.fill, resolved.alphas[2]);
  }, palette["fill-38"]),
  liftedTile: accented((look, scheme) => {
    const { fill, alphas } = tile(look, scheme);
    return toHex(over(fromHex(fill), alphas[1]!, fromHex(look[scheme].surface)));
  }, palette.bubble),
  onTile: accented((look, scheme) => tile(look, scheme).ink, palette.ink),
  onTileQuiet: accented((look, scheme) => withAlpha(tile(look, scheme).ink, 0.72), palette["ink-85"]),
  taskbar: accented(
    (look, scheme) => withAlpha(neutral(look) ? look[scheme].surfaceContainerHighest : look[scheme].primaryContainer, TASKBAR_ACCENT_ALPHA),
    palette["fill-12"],
  ),
  solidTaskbar: accented((look, scheme) => look[scheme].surfaceContainer, SOLID_TASKBAR),
  checked: accented((look) => withAlpha(look.accent, CHECKED_ALPHA), palette["fill-16"]),
  focus: accented(
    (look, scheme) =>
      withAlpha(scheme === "dark" ? toHex(over(fromHex(look.accent), DARK_FOCUS_MIX, WHITE)) : look.accent, FOCUS_ALPHA),
    palette["ink-30"],
  ),
} satisfies Record<string, Color>;
