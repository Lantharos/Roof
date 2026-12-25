import { after, controlToplevel, peek, toplevels } from "@lantharos/adler";

import { recentWindows } from "../../../../../../app/windows.ts";
import { onActiveWorkspace } from "../../overlays/switchers/switchable.ts";
import { closePanels } from "../../panels/frame/close.ts";

const PEEK_DELAY = 450;

let hidden: number[] = [];
let peeking = false;
let waiting = () => {};

function setPeeking(on: boolean) {
  if (on === peeking) return;
  peeking = on;
  peek(on);
}

export function toggleDesktop() {
  closePanels();
  const shown = recentWindows().filter((window) => !window.minimized && onActiveWorkspace(window));
  if (shown.length > 0) {
    hidden = shown.map((window) => window.id);
    hidden.forEach((id) => controlToplevel(id, "minimize"));
    return;
  }
  const here = new Set(toplevels().filter(onActiveWorkspace).map((window) => window.id));
  hidden.filter((id) => here.has(id)).reverse().forEach((id) => controlToplevel(id, "activate"));
  hidden = [];
}

export function hoverPeek(over: boolean) {
  waiting();
  if (over) waiting = after(PEEK_DELAY, () => setPeeking(true));
  else setPeeking(false);
}

export function clickPeek() {
  waiting();
  setPeeking(false);
  toggleDesktop();
}
