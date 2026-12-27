import { after, type Style } from "@lantharos/adler";

import type { Edge } from "../frame/model.ts";
import { away } from "../frame/place.ts";
import type { AutoHide } from "../hiding/autohide.ts";

export const FADE_OUT_MS = 167;
const FADE_IN_MS = 250;
const ARRIVING_MS = 1000;
const SLIDE_MS = 200;

let arriving = true;
after(ARRIVING_MS, () => (arriving = false));

export interface Fade {
  style(): Style;
}

function arrival(edge: Edge, distance: number): Style | undefined {
  return arriving ? away(edge, distance) : undefined;
}

export function slide(edge: Edge, distance: number, hide: AutoHide): Style {
  return {
    width: "100%",
    height: "100%",
    ...away(edge, hide.revealed() ? 0 : distance),
    starting: arrival(edge, distance),
    settle: "smooth",
    settleDuration: SLIDE_MS,
  };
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
