import { after, createEffect, createMemo, createSignal, untrack } from "@lantharos/adler";

import { FADE_MS, HIDE_MS, levelOf, Osd, shownOn, type Notice } from "../../../../app/controls/osd.tsx";
import { notice } from "./feeds.ts";

const [shown, setShown] = createSignal(false);
const [present, setPresent] = createSignal(false);
const [current, setCurrent] = createSignal<Notice | null>(null);
let stopHiding = () => {};

const BOTTOM = 24;

export function followNotices() {
  createEffect(() => {
    const next = notice();
    if (!next) return;
    untrack(() => {
      stopHiding();
      setCurrent(next);
      setPresent(true);
      setShown(true);
      stopHiding = after(HIDE_MS, () => {
        setShown(false);
        stopHiding = after(FADE_MS, () => setPresent(false));
      });
    });
  });
}

export function LockNotice(props: { output: () => string }) {
  const visible = createMemo(() => present() && shownOn(current()!, props.output()));
  return () =>
    visible() && (
      <view style={{ position: "absolute", inset: [null, 0, BOTTOM, 0], direction: "row", justify: "center" }}>
        <Osd notice={() => current()!} level={() => levelOf(current()!, props.output())} shown={shown} />
      </view>
    );
}
