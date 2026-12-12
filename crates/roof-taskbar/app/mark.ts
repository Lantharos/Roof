import { tone, type Color } from "@lantharos/adler";

const INK: Color = { light: "#5f6a78", dark: "#ffffff" };
const SHADE = "#a3adb8";

const tile = (x: number, y: number) =>
  `M${x + 7.5} ${y}h8a7.5 7.5 0 0 1 7.5 7.5v8a7.5 7.5 0 0 1-7.5 7.5h-8a7.5 7.5 0 0 1-7.5-7.5v-8a7.5 7.5 0 0 1 7.5-7.5Z`;
const SWOOSH =
  "M40.54 11.74C46.46 9.1 48.35-1.81 50.99 4.12C53.63 10.04 50.96 16.98 45.04 19.62C39.11 22.26 32.17 19.59 29.53 13.67C26.89 7.74 34.61 14.37 40.54 11.74Z";

export type MarkPart = "topLeft" | "swoosh" | "bottomRight" | "bottomLeft";

export const MARK_PARTS: MarkPart[] = ["topLeft", "swoosh", "bottomRight", "bottomLeft"];

const PATHS: Record<MarkPart, string> = {
  topLeft: tile(0, 0),
  swoosh: SWOOSH,
  bottomRight: tile(29, 29),
  bottomLeft: tile(0, 29),
};

const INKED: Record<MarkPart, boolean> = { topLeft: true, swoosh: false, bottomRight: true, bottomLeft: false };

export const markPart = (part: MarkPart) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="52" height="52" viewBox="0 0 52 52"><path d="${PATHS[part]}" fill="${INKED[part] ? tone(INK) : SHADE}"/></svg>`;
