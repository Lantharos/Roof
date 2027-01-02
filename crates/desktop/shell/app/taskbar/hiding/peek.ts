import { after } from "@lantharos/adler";
import { controlToplevel, peek } from "@lantharos/adler/shell";

import { recentWindows } from "../../../../../../app/session/windows.ts";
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
  const windows = recentWindows();
  const here = windows.filter(onActiveWorkspace);
  const shown = here.filter((window) => !window.minimized).map((window) => window.id);
  const elsewhere = hidden.filter((id) => windows.some((window) => window.id === id && !onActiveWorkspace(window)));
  if (shown.length > 0) shown.forEach((id) => controlToplevel(id, "minimize"));
  else hidden.filter((id) => here.some((window) => window.id === id)).reverse().forEach((id) => controlToplevel(id, "activate"));
  hidden = [...elsewhere, ...shown];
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
