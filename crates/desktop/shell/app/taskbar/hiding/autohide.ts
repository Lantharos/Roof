import { after, createEffect, createMemo, createSignal, onCleanup, outputs, untrack, windowsOver, type Area } from "@lantharos/adler";

import { recentWindows } from "../../../../../../app/session/windows.ts";
import { statusPanel } from "../../panels/frame/status.ts";
import { onActiveWorkspace } from "../../overlays/switchers/switchable.ts";
import { startShown } from "../../start/state.ts";
import { panelOutput } from "../frame/anchors.ts";
import { extendsOverWallpaper } from "../frame/layout.ts";
import type { Edge } from "../frame/model.ts";
import { focusedOutput } from "../keyboard/focus.ts";
import { layout } from "../frame/screens.ts";

const HIDE_DELAY = 450;

function band(screen: { width: number; height: number }, edge: Edge, depth: number): Area {
  switch (edge) {
    case "bottom":
      return { x: 0, y: screen.height - depth, width: screen.width, height: depth };
    case "top":
      return { x: 0, y: 0, width: screen.width, height: depth };
    case "left":
      return { x: 0, y: 0, width: depth, height: screen.height };
    case "right":
      return { x: screen.width - depth, y: 0, width: depth, height: screen.height };
  }
}

export interface AutoHide {
  revealed: () => boolean;
  overlapping: () => boolean;
  hiding: () => boolean;
  active: () => boolean;
  hover(over: boolean): void;
}

export function createAutoHide(output: number, edge: Edge): AutoHide {
  const mode = () => layout(output)?.autoHide ?? "never";
  const [hovered, setHovered] = createSignal(0);
  const screen = createMemo(() => outputs().find((candidate) => candidate.id === output));
  const watched = createMemo(() => {
    const shown = screen();
    const current = layout(output);
    if (!current || !shown || (current.autoHide !== "windows" && !extendsOverWallpaper(current))) return null;
    return band(shown, edge, current.clearance);
  });
  const windows = windowsOver(() => output, watched);
  const overlapping = createMemo(() => windows().length > 0);
  const active = () => panelOutput() === output && layout(output)?.edge === edge && (startShown() || statusPanel.shown());
  const fullscreen = createMemo(() => recentWindows().find((window) => window.output === output && !window.minimized && onActiveWorkspace(window) && (window.fullscreen || !window.alwaysOnTop))?.fullscreen);
  const wanted = () => mode() === "never" || hovered() > 0 || active() || focusedOutput() === output || (mode() === "windows" && !overlapping());
  const [revealed, setRevealed] = createSignal(true);
  let waiting = () => {};
  onCleanup(() => waiting());
  createEffect(() => {
    const want = wanted();
    waiting();
    if (want) setRevealed(true);
    else if (untrack(revealed)) waiting = after(HIDE_DELAY, () => setRevealed(false));
  });
  return {
    revealed: () => revealed() && (!fullscreen() || active() || focusedOutput() === output),
    overlapping,
    active,
    hiding: () => mode() !== "never",
    hover: (over) => setHovered((count) => Math.max(0, count + (over ? 1 : -1))),
  };
}
