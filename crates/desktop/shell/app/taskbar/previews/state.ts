import { after, createSignal } from "@lantharos/adler";

import type { Group } from "../dock/groups.ts";
import type { Slot } from "../dock/dock.tsx";

const OPEN_DELAY = 280;
const CLOSE_DELAY = 180;
const CLOSE_MS = 83;

export interface Shown {
  key: string;
  output: number;
}

const [shown, setShown] = createSignal<Shown | null>(null);
const [leaving, setLeaving] = createSignal(false);
const [windows, setWindows] = createSignal<number[]>([]);
const [cardFocus, setCardFocus] = createSignal<number | null>(null);
let pending = () => {};

function schedule(delay: number, run: () => void) {
  pending();
  pending = after(delay, run);
}

export function closePreviews() {
  if (leaving()) return;
  pending();
  setCardFocus(null);
  if (!shown()) return;
  setLeaving(true);
  pending = after(CLOSE_MS, () => {
    setShown(null);
    setLeaving(false);
  });
}

export const previewed = windows;
export { cardFocus, setCardFocus };

function open(target: Shown, ids: number[]) {
  setLeaving(false);
  setWindows(ids);
  setShown(target);
}

export interface PreviewState {
  hover(over: boolean): void;
  openNow(): boolean;
  keep(over: boolean): void;
  open(): boolean;
  leaving(): boolean;
}

export function previewState(group: Group, slot: Slot, beforeOpen: () => void): PreviewState {
  const target = { key: group.key, output: slot.output };
  const mine = () => shown()?.key === target.key && shown()?.output === target.output;
  const keep = (over: boolean) => {
    if (!leaving()) over ? pending() : schedule(CLOSE_DELAY, closePreviews);
  };
  const show = () => {
    if (group.windows.length === 0) return closePreviews();
    beforeOpen();
    open(target, group.windows.map((window) => window.id));
  };
  return {
    openNow() {
      pending();
      if (group.windows.length === 0) return false;
      show();
      return true;
    },
    hover(over) {
      if (!over) return keep(false);
      if (mine() && !leaving()) return pending();
      schedule(OPEN_DELAY, show);
    },
    keep,
    open: mine,
    leaving: () => mine() && leaving(),
  };
}
