import { after, createEffect, createMemo, createSignal, untrack, type Style } from "@lantharos/adler";
import { displaysOn, feed, idle } from "@lantharos/adler/shell";

import { backdrop } from "../../../../app/look/frost.tsx";
import { powerRefused } from "./feeds.ts";

interface Start {
  awake?: boolean;
  idle: number | null;
}

const ENTRANCE_MS = 546;
const MANUAL_FADE_MS = 300;
const IDLE_FADE_MS = 10_000;
const LIGHT_MS = 200;

const start = feed<Start>("shade");

const painted = createMemo(() => !!backdrop());
const [cover, setCover] = createSignal({ dark: false, milliseconds: 0 });
let watching: (() => void) | null = null;
let cancel = () => {};
let off = false;

export function light() {
  cancel();
  watching?.();
  watching = null;
  if (untrack(cover).dark) setCover({ dark: false, milliseconds: LIGHT_MS });
}

function fade(milliseconds: number) {
  setCover({ dark: true, milliseconds });
  watching ??= idle(1, { resumed: light });
}

export function blackout(then: () => void) {
  fade(MANUAL_FADE_MS);
  after(MANUAL_FADE_MS, then);
}

export function shade(asleep: () => void, awake?: () => boolean) {
  let begun = false;
  createEffect(() => {
    const shown = start();
    if (!shown || begun) return;
    begun = true;
    if (!shown.awake && untrack(displaysOn)) cancel = after(ENTRANCE_MS + MANUAL_FADE_MS, () => awake?.() || fade(MANUAL_FADE_MS));
    if (shown.idle)
      idle(shown.idle, {
        idled: () => {
          asleep();
          fade(IDLE_FADE_MS);
        },
      });
  });
  createEffect(() => {
    if (!displaysOn()) {
      off = true;
      cancel();
      setCover({ dark: true, milliseconds: 0 });
    } else if (off && painted()) {
      off = false;
      light();
    }
  });
  createEffect(() => powerRefused() && light());
}

export function Shade() {
  const style = (): Style => {
    const { dark, milliseconds } = cover();
    return {
      position: "absolute",
      inset: [0, 0, 0, 0],
      background: "#000000",
      opacity: dark ? 1 : 0,
      settle: "smooth",
      settleDuration: milliseconds,
    };
  };
  return <view style={style} />;
}
