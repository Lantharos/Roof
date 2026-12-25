import { after, type Style } from "@lantharos/adler";

import type { Edge } from "../frame/model.ts";
import { away } from "../frame/place.ts";

export const FADE_OUT_MS = 167;
const FADE_IN_MS = 250;
const ARRIVING_MS = 1000;

let arriving = true;
after(ARRIVING_MS, () => (arriving = false));

export interface Fade {
  style(): Style;
}

export function arrival(edge: Edge, distance: number): Style | undefined {
  return arriving ? away(edge, distance) : undefined;
}

export function fadeOf(leaving: () => boolean, swapped: boolean): Fade {
  return {
    style: () =>
      leaving()
        ? { opacity: 0, settle: "smooth", settleDuration: FADE_OUT_MS }
        : swapped
          ? { opacity: 1, starting: { opacity: 0 }, settle: "smooth", settleDuration: FADE_IN_MS }
          : {},
  };
}
