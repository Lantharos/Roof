export type Rgb = [number, number, number];
export type Channels = [number, number, number];

const LUMA: Channels = [0.2126, 0.7152, 0.0722];

const toLinear = (channel: number) => {
  const value = channel / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
};

export const clampUnit = (value: number) => Math.min(1, Math.max(0, value));
export const luma = (color: number[]) => color.reduce((sum, channel, index) => sum + channel * LUMA[index]!, 0);
export const mix = (from: Channels, to: Channels, amount: number) => from.map((value, index) => value + (to[index]! - value) * amount) as Channels;
const relativeLuminance = (color: Rgb) => luma(color.map(toLinear));

export function toneOf(color: Rgb): number {
  const luminance = relativeLuminance(color);
  return luminance > 0.008856 ? 116 * Math.cbrt(luminance) - 16 : luminance * 903.2962962;
}

export function contrast(first: Rgb, second: Rgb): number {
  const [lighter, darker] = [first, second].map(relativeLuminance).sort((a, b) => b - a) as [number, number];
  return (lighter + 0.05) / (darker + 0.05);
}

export function fromHex(hex: string): { rgb: Rgb; alpha: number } {
  const value = hex.slice(1);
  const channel = (index: number) => parseInt(value.slice(index * 2, index * 2 + 2), 16);
  return { rgb: [channel(0), channel(1), channel(2)], alpha: value.length > 6 ? channel(3) / 255 : 1 };
}

export const toHex = (color: Rgb) => `#${color.map((channel) => Math.round(Math.min(255, Math.max(0, channel))).toString(16).padStart(2, "0")).join("")}`;
