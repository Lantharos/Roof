import { after, createEffect, createMemo, createSignal, feed, onCleanup, post, type Accessor } from "@lantharos/adler";

const SETTLE_MS = 5000;
const trial = feed<boolean>("startupTrial");
const [laidOut, setLaidOut] = createSignal(false);
export { laidOut };

export function startupLayout(width: number, height: number) {
  if (width > 0 && height > 0) setLaidOut(true);
}

export function confirmStartup(available: Accessor<boolean>) {
  const ready = createMemo(() => trial() && laidOut() && available());
  createEffect(() => {
    if (ready()) onCleanup(after(SETTLE_MS, () => post("startupReady", null)));
  });
}
