import { after, batch, createSignal } from "@lantharos/adler";

import { afterFluid } from "../../../../../../app/look/motion.ts";
import type { Group } from "../dock/groups.ts";
import type { Slot } from "../dock/dock.tsx";

const OPEN_DELAY = 500;
const SWITCH_DELAY = 120;
const CLOSE_DELAY = 180;

export interface Shown {
  key: string;
  output: number;
}

const [shown, setShown] = createSignal<Shown | null>(null);
const [leaving, setLeaving] = createSignal(false);
const [windows, setWindows] = createSignal<number[]>([]);
const [cardFocus, setCardFocus] = createSignal<number | null>(null);
let pending = () => {};
let finishClosing = () => {};

function schedule(delay: number, run: () => void) {
  pending();
  pending = after(delay, run);
}

export function closePreviews() {
  pending();
  if (leaving()) return;
  setCardFocus(null);
  if (!shown()) return;
  setLeaving(true);
  finishClosing = afterFluid(() => {
    finishClosing = () => {};
    setShown(null);
    setLeaving(false);
  });
}

export const previewed = windows;
export { cardFocus, setCardFocus };

export interface PreviewState {
  hover(over: boolean): void;
  openNow(): boolean;
  keep(over: boolean): void;
  open(): boolean;
  leaving(): boolean;
}

export function previewState(group: () => Group, slot: Slot, beforeOpen: () => void): PreviewState {
  const mine = () => shown()?.key === group().key && shown()?.output === slot.output;
  const keep = (over: boolean) => {
    if (over || leaving()) pending();
    else schedule(CLOSE_DELAY, closePreviews);
  };
  const show = () => {
    const current = group();
    if (current.windows.length === 0) return closePreviews();
    beforeOpen();
    finishClosing();
    finishClosing = () => {};
    batch(() => {
      setLeaving(false);
      setWindows(current.windows.map((window) => window.id));
      if (!mine()) setShown({ key: current.key, output: slot.output });
    });
  };
  return {
    openNow() {
      pending();
      if (group().windows.length === 0) return false;
      show();
      return true;
    },
    hover(over) {
      if (!over) return keep(false);
      if (mine()) {
        pending();
        if (leaving()) show();
        return;
      }
      schedule(shown() ? SWITCH_DELAY : OPEN_DELAY, show);
    },
    keep,
    open: mine,
    leaving: () => mine() && leaving(),
  };
}
