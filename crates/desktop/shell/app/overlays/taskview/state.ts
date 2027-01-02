import { after, createEffect, createMemo, createSignal, motion, untrack } from "@lantharos/adler";
import { feed, measureToplevels, outputs, peek, toplevels, workspaces, type Toplevel } from "@lantharos/adler/shell";

import { recentWindows } from "../../../../../../app/session/windows.ts";
import { locked } from "../../feeds.ts";
import { onActiveWorkspace } from "../switchers/switchable.ts";
import { setDragging } from "./drag.ts";
import { windowSlots, type Rect } from "./grid.ts";
import { screenOutput, setCornerOutput, stripTop } from "./screen.ts";

export const CARD_HEADER = 30;
const MARGIN = 40;
const SPACING = 28;
const CLOSE_MS = 300;

export interface Placed {
  window: Toplevel;
  slot: Rect;
  origin: { x: number; y: number; scale: number };
}

const [opened, setOpened] = createSignal(false);
const [progress, setProgress] = createSignal(0);
const [following, setFollowing] = createSignal(false);
export const [focused, setFocused] = createSignal(0);
const [raised, setRaised] = createSignal<number | null>(null);
let stopClosing = () => {};

export const closing = createMemo(() => progress() === 0 && !following());

export { opened, progress, following };

const shownWindows = createMemo(() => toplevels().filter((window) => onActiveWorkspace(window) && window.place));

export const placed = createMemo<Placed[]>(() => {
  const screen = screenOutput();
  if (!screen) return [];
  const windows = shownWindows();
  const area = { x: MARGIN, y: MARGIN, width: screen.width - 2 * MARGIN, height: stripTop() - 2 * MARGIN };
  const slots = windowSlots(
    windows.map((window) => window.place!),
    area,
    SPACING,
    CARD_HEADER,
  );
  return windows.map((window, index) => {
    const slot = slots[index]!;
    const frame = window.place!;
    if (window.minimized) return { window, slot, origin: { x: 0, y: 0, scale: 1 } };
    const scale = frame.width / slot.width;
    const home = outputs().find((output) => output.id === frame.output) ?? screen;
    const x = home.x - screen.x + frame.x - slot.x;
    const y = home.y - screen.y + frame.y - slot.y - CARD_HEADER * scale;
    return { window, slot, origin: { x, y, scale } };
  });
});

/** The cards from the bottom one up, as their windows are stacked. */
export const stacked = createMemo(() => {
  const first = raised();
  const recent = recentWindows().map((window) => window.id).sort((a, b) => Number(b === first) - Number(a === first));
  const depth = ({ window }: Placed) => recent.indexOf(window.id) - (window.alwaysOnTop ? recent.length : 0);
  return placed().toSorted((a, b) => depth(b) - depth(a));
});

const arrangement = createMemo(() => JSON.stringify(toplevels(), ["id", "output", "workspace", "minimized", "maximized", "fullscreen"]));

createEffect(() => {
  if (!opened()) return;
  arrangement();
  workspaces().active;
  untrack(measureToplevels);
});

const hotCorner = feed<{ output: string }>("hot-corner");

createEffect(() => {
  const corner = hotCorner();
  if (!corner) return;
  untrack(() => {
    if (locked() || opened()) return;
    setCornerOutput(corner.output);
    openTaskView();
  });
});

function openTaskView() {
  stopClosing();
  setFocused(0);
  if (!opened()) peek("hide");
  setOpened(true);
  setFollowing(false);
  setProgress(1);
}

export function closeTaskView() {
  if (!opened()) return;
  setFollowing(false);
  setDragging(null);
  setProgress(0);
  stopClosing();
  const finish = () => {
    peek(false);
    setOpened(false);
    setRaised(null);
    setCornerOutput(undefined);
  };
  if (motion() === "off") finish();
  else stopClosing = after(CLOSE_MS, finish);
}

/** Closes with a window's card above the others, as the window is about to be. */
export function closeOnto(window: number) {
  setRaised(window);
  closeTaskView();
}

export function toggleTaskView() {
  if (opened() && progress() > 0) closeTaskView();
  else openTaskView();
}

export function followTaskView(shown: number) {
  stopClosing();
  if (!opened()) {
    peek("hide");
    setFocused(0);
    setOpened(true);
  }
  setFollowing(true);
  setProgress(shown);
}

export function settleTaskView(open: boolean) {
  if (open) openTaskView();
  else closeTaskView();
}
