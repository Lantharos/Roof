import { after, createEffect, createMemo, createSignal, For, hideLayer, outputs, render, showLayer, untrack } from "@lantharos/adler";

import { FADE_MS, HIDE_MS, levelOf, Osd, shownOn, type Notice } from "../../../../app/osd.tsx";
import { followScheme } from "../../../../app/scheme.ts";
import { followDictation } from "./dictation/keys.ts";
import { DictationPill } from "./dictation/pill.tsx";
import { stage } from "./dictation/pill-state.ts";
import { desktop, notice } from "./feeds.ts";
import { followKeys } from "./keys.ts";

const MARGIN = 24;
const ROOM: [number, number] = [640, 160];
const GAP = 8;

const [shown, setShown] = createSignal(false);
const [current, setCurrent] = createSignal<Notice | null>(null);
let stopHiding = () => {};
let size = ROOM;

function place() {
  showLayer(size[0], size[1], 0, { bottom: MARGIN });
}

createEffect(() => {
  const next = notice();
  if (!next) return;
  untrack(() => {
    stopHiding();
    setCurrent(next);
    setShown(true);
    stopHiding = after(HIDE_MS, () => {
      setShown(false);
      stopHiding = after(FADE_MS, () => setCurrent(null));
    });
  });
});

const showing = createMemo(() => !!current() || stage() !== "hidden");

createEffect(() => {
  if (!showing()) return hideLayer();
  size = ROOM;
  untrack(place);
});

function measured(width: number, height: number) {
  const fitted: [number, number] = [Math.ceil(width), Math.ceil(height)];
  if (!width || (fitted[0] === size[0] && fitted[1] === size[1])) return;
  size = fitted;
  place();
}

function Pill(props: { output: () => string }) {
  return () => {
    const showing = current();
    if (!showing || !shownOn(showing, props.output())) return null;
    return <Osd notice={() => current() ?? showing} level={() => levelOf(current() ?? showing, props.output())} shown={shown} />;
  };
}

followScheme(desktop);
followKeys();
followDictation();

const mainOutput = () => outputs().find((output) => output.main)?.name ?? "";

render(() => (
  <view class="w-full h-full">
    <view class="w-full h-full flex justify-center items-end">
      <view class="shrink-0 flex-col items-center" style={{ gap: GAP }} onLayout={measured}>
        <DictationPill />
        <Pill output={mainOutput} />
      </view>
    </view>
    <For each={() => outputs().filter((output) => !output.main)} by={(output) => output.id}>
      {(output) => (
        <cover output={output().id} class="w-full h-full flex justify-center items-end">
          <view class="shrink-0">
            <Pill output={() => output().name} />
          </view>
        </cover>
      )}
    </For>
  </view>
));
