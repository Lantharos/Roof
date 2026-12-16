import { after, controlToplevel, peek, toplevels } from "@lantharos/adler";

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
  const shown = toplevels().filter((window) => !window.minimized);
  if (shown.length > 0) {
    hidden = shown.map((window) => window.id);
    hidden.forEach((id) => controlToplevel(id, "minimize"));
    return;
  }
  const open = new Set(toplevels().map((window) => window.id));
  hidden.filter((id) => open.has(id)).forEach((id) => controlToplevel(id, "activate"));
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
