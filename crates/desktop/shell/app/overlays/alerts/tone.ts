import type { Scheme } from "@lantharos/adler";

export type Rgb = [number, number, number];

const LIGHT_FROM = 140;

export function toneOf([red, green, blue]: Rgb): Scheme {
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue >= LIGHT_FROM ? "light" : "dark";
}

export function hexOf(rgb: Rgb): string {
  return "#" + rgb.map((channel) => channel.toString(16).padStart(2, "0")).join("");
}
