import { after, batch, createSignal } from "@lantharos/adler";

import { afterFluid } from "../../../../../../app/motion.ts";
import type { Group } from "../dock/groups.ts";
import type { Slot } from "../dock/dock.tsx";

const OPEN_DELAY = 280;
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

export function previewState(group: Group, slot: Slot, beforeOpen: () => void): PreviewState {
  const target = { key: group.key, output: slot.output };
  const mine = () => shown()?.key === target.key && shown()?.output === target.output;
  const keep = (over: boolean) => {
    if (over || leaving()) pending();
    else schedule(CLOSE_DELAY, closePreviews);
  };
  const show = () => {
    if (group.windows.length === 0) return closePreviews();
    beforeOpen();
    finishClosing();
    finishClosing = () => {};
    batch(() => {
      setLeaving(false);
      setWindows(group.windows.map((window) => window.id));
      if (!mine()) setShown(target);
    });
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
      if (mine()) {
        pending();
        if (leaving()) show();
        return;
      }
      schedule(OPEN_DELAY, show);
    },
    keep,
    open: mine,
    leaving: () => mine() && leaving(),
  };
}
