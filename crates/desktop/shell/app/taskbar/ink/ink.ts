import { createMemo, highContrast, scheme, type Scheme, type Shadow } from "@lantharos/adler";

import type { Bar } from "../frame/layout.ts";
import { EDGES, FADE, fadeDepth, type Edge, type Look } from "../frame/model.ts";
import { layout, shownOutputs } from "../frame/screens.ts";
import { clampUnit, contrast, fromHex, luma, mix, toneOf, type Channels, type Rgb } from "./color.ts";
import { floorOn, type Floor } from "./floor.ts";

const TEXT_CONTRAST = 4.5;
const COMFORTABLE_CONTRAST = 5;
const LIGHT_FLOOR = 62;
const DARK_FLOOR = 38;
const OTHER: Record<Scheme, Scheme> = { light: "dark", dark: "light" };

const INK: Record<Scheme, Rgb> = { light: [0x1b, 0x1b, 0x1f], dark: [255, 255, 255] };
const SHADING: Record<Scheme, Shading> = {
  light: { dim: 0, lift: 0.7, saturation: 1.9 },
  dark: { dim: 0.55, lift: 0, saturation: 1 },
};
const CLEAR: Record<Scheme, string> = { light: "#fafafc57", dark: "#00000000" };
const TINTED: Record<Scheme, string> = { light: "#fafafc75", dark: "#14141833" };
const SOLID: Record<Scheme, string> = { light: "#f3f3f5", dark: "#1b1b1f" };
const ACCENT: Record<Scheme, string> = { light: "#1b1b1f15", dark: "#ffffff1f" };

interface Shading {
  dim: number;
  lift: number;
  saturation: number;
}

interface Surface {
  tint: string;
  strength?: number;
  glass: boolean;
}

export type Halo = "none" | "soft" | "strong";

export interface Halos {
  icon: Shadow;
  text: Shadow;
}

export interface TaskbarInk {
  surface: Scheme;
  ink: Scheme;
  backing: string | null;
  halo: Halo;
  status: Halo;
  behind: Rgb | null;
}

const smoothstep = (low: number, high: number, value: number) => {
  const t = clampUnit((value - low) / (high - low));
  return t * t * (3 - 2 * t);
};

function shadeLikeGlass(color: Channels, { dim, lift, saturation }: Shading): Channels {
  const brightness = luma(color);
  const dimmed = color.map((channel) => channel * (1 - dim * smoothstep(0.3, 0.95, brightness))) as Channels;
  const lifted = mix(dimmed, [1, 1, 1], lift * (1 - smoothstep(0.1, 0.9, brightness)));
  const grey = luma(lifted);
  return mix([grey, grey, grey], lifted, saturation).map(clampUnit) as Channels;
}

function backdrops(surface: Surface, shading: Shading, under: Floor): Rgb[] {
  const { rgb, alpha } = fromHex(surface.tint);
  const over = rgb.map((channel) => channel / 255) as Channels;
  return [under.color, ...under.extremes].map((color) => {
    const behind = color.map((channel) => channel / 255) as Channels;
    const shown = mix(surface.glass ? shadeLikeGlass(behind, shading) : behind, over, alpha * (surface.strength ?? 1));
    return shown.map((channel) => Math.round(channel * 255)) as Rgb;
  });
}

const worst = (ink: Rgb, under: Rgb[]) => Math.min(...under.map((backdrop) => contrast(ink, backdrop)));

function inkFor(chosen: Scheme, under: Rgb[]): Scheme {
  const own = worst(INK[chosen], under);
  if (own >= COMFORTABLE_CONTRAST) return chosen;
  return worst(INK[OTHER[chosen]], under) > own ? OTHER[chosen] : chosen;
}

function fadeBehind({ touch, clearance, metrics }: Bar): number {
  return touch ? 1 : (1 - (metrics.margin + metrics.thickness / 2) / fadeDepth(clearance)) ** 2;
}

function surfaceOf(bar: Bar, look: Look, chosen: Scheme, opaque: boolean): Surface {
  switch (look) {
    case "glass":
      return opaque ? { tint: "#000000", glass: false } : { tint: CLEAR[chosen], glass: true };
    case "solid":
      return { tint: SOLID[chosen], glass: false };
    case "accent":
      return { tint: ACCENT[chosen], glass: true };
    case "gradient":
      return { tint: FADE[chosen], strength: fadeBehind(bar), glass: false };
    case "transparent":
      return { tint: "#00000000", glass: false };
  }
}

function floorScheme(style: Scheme, opaque: boolean, under: Floor | null): Scheme {
  if (opaque || !under) return style;
  const tone = toneOf(under.color);
  if (tone >= LIGHT_FLOOR) return "light";
  if (tone <= DARK_FLOOR) return "dark";
  return style;
}

function choose(bar: Bar, style: Scheme, under: Floor | null): TaskbarInk {
  const look = highContrast() ? "solid" : bar.look;
  const opaque = look === "glass" && bar.pureBlack && style === "dark";
  const gradient = look === "gradient";
  const chosen = floorScheme(style, opaque || gradient, under);
  const transparent = look === "transparent" || gradient;
  const resting: TaskbarInk = { surface: chosen, ink: chosen, backing: null, halo: transparent ? "soft" : "none", status: transparent ? "soft" : "none", behind: null };
  if (!under) return { ...resting, surface: style, ink: style };
  const surface = surfaceOf(bar, look, chosen, opaque);
  const over = (shown: Surface) => {
    const under_ = backdrops(shown, SHADING[chosen], under);
    const ink = gradient ? chosen : inkFor(chosen, under_);
    return { under: under_, ink, contrast: worst(INK[ink], under_) };
  };
  const plain = over(surface);
  const backed = look === "glass" && !opaque && under.busy && plain.contrast < COMFORTABLE_CONTRAST;
  const picked = backed ? over({ tint: TINTED[chosen], glass: true }) : plain;
  const readable = picked.contrast >= TEXT_CONTRAST;
  const status: Halo = readable ? resting.status : transparent ? (under.busy ? "strong" : resting.status) : "soft";
  return { surface: chosen, ink: picked.ink, backing: backed ? TINTED[chosen] : null, halo: resting.halo, status, behind: picked.under[0]! };
}

function inkOn(edge: Edge): TaskbarInk {
  const bar = [layout(), ...shownOutputs().map(({ id }) => layout(id))].flatMap((shown) => shown?.bars ?? []).find((shown) => shown.edge === edge);
  const style = scheme();
  if (!bar) return { surface: style, ink: style, backing: null, halo: "none", status: "none", behind: null };
  return choose(bar, style, floorOn(edge));
}

const inks = new Map(EDGES.map((edge) => [edge, createMemo(() => inkOn(edge))] as const));
export const taskbarInk = (edge: Edge) => inks.get(edge)!();

const HALO: Record<Scheme, string> = { light: "#ffffff", dark: "#000000" };
const alpha = (ink: Scheme, amount: number) => HALO[ink] + Math.round(amount * 255).toString(16).padStart(2, "0");

export function halosOf(halo: Halo, ink: Scheme): Halos | null {
  if (halo === "none") return null;
  if (halo === "strong") return { icon: { blur: 2, spread: 1, color: alpha(ink, 0.8) }, text: { blur: 2, spread: 1, color: alpha(ink, 0.9) } };
  return { icon: { y: 1, blur: 2, color: alpha(ink, 0.3) }, text: { y: 1, blur: 3, color: alpha(ink, 0.65) } };
}
