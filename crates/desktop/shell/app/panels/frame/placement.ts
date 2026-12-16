import { outputs } from "@lantharos/adler";

import { panelOutput } from "../../taskbar/frame/anchors.ts";
import { layout } from "../../taskbar/frame/screens.ts";

const GAP = 12;
const FAR_MARGIN = 14;
const SIDES = { bottom: "top", top: "bottom", left: "right", right: "left" } as const;

export function panelSide() {
  return SIDES[layout()?.edge ?? "bottom"];
}

export function panelGap() {
  const current = layout();
  return current?.shown ? GAP + (current.metrics.thickness - current.metrics.button) / 2 : GAP;
}

export function panelRoom() {
  const screen = outputs().find((output) => output.id === panelOutput());
  return Math.max(0, (screen?.height ?? 0) - (layout()?.reserved ?? 0) - GAP - FAR_MARGIN);
}
