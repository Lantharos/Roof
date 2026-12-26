import { after, createEffect, createSignal, feed, idle, type Style } from "@lantharos/adler";

import { powerRefused } from "./feeds.ts";

interface Start {
  dark: boolean;
  awake?: boolean;
  idle: number | null;
}

const ENTRANCE_MS = 546;
const MANUAL_FADE_MS = 300;
const IDLE_FADE_MS = 10_000;

const start = feed<Start>("shade");
const wake = feed<number>("wake");

const [fading, setFading] = createSignal<number | null>(null);
let watching: (() => void) | null = null;

function light() {
  watching?.();
  watching = null;
  setFading(null);
}

function fade(milliseconds: number) {
  setFading(milliseconds);
  watching ??= idle(1, { resumed: light });
}

export function blackout(then: () => void) {
  fade(MANUAL_FADE_MS);
  after(MANUAL_FADE_MS, then);
}

export function shade(asleep: () => void) {
  let begun = false;
  createEffect(() => {
    const shown = start();
    if (!shown || begun) return;
    begun = true;
    if (shown.dark) fade(0);
    else if (!shown.awake) after(ENTRANCE_MS + MANUAL_FADE_MS, () => fade(MANUAL_FADE_MS));
    if (shown.idle)
      idle(shown.idle, {
        idled: () => {
          asleep();
          fade(IDLE_FADE_MS);
        },
      });
  });
  createEffect(() => wake() && light());
  createEffect(() => powerRefused() && light());
}

export function Shade() {
  const style = (): Style => {
    const milliseconds = fading();
    return {
      position: "absolute",
      inset: [0, 0, 0, 0],
      background: "#000000",
      opacity: milliseconds === null ? 0 : 1,
      settle: "smooth",
      settleDuration: milliseconds ?? 0,
    };
  };
  return <view style={style} />;
}
