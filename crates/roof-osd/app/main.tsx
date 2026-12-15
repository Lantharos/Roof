import { after, createEffect, createSignal, For, hideLayer, outputs, render, showLayer, untrack } from "@lantharos/adler";

import { FADE_MS, HIDE_MS, levelOf, Osd, shownOn, type Notice } from "../../../app/osd.tsx";
import { followScheme } from "../../../app/scheme.ts";
import { desktop, notice } from "./feeds.ts";
import { followKeys } from "./keys.ts";

const MARGIN = 24;
const ROOM: [number, number] = [640, 96];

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
    const opening = !current();
    setCurrent(next);
    setShown(true);
    if (opening) {
      size = ROOM;
      place();
    }
    stopHiding = after(HIDE_MS, () => {
      setShown(false);
      stopHiding = after(FADE_MS, () => {
        setCurrent(null);
        hideLayer();
      });
    });
  });
});

function measured(width: number, height: number) {
  const fitted: [number, number] = [Math.ceil(width), Math.ceil(height)];
  if (!width || (fitted[0] === size[0] && fitted[1] === size[1])) return;
  size = fitted;
  place();
}

function Pill(props: { output: () => string; measure?: boolean }) {
  return () => {
    const showing = current();
    if (!showing || !shownOn(showing, props.output())) return null;
    return (
      <view class="w-full h-full flex justify-center items-end">
        <view class="shrink-0" onLayout={props.measure ? measured : undefined}>
          <Osd notice={() => current() ?? showing} level={() => levelOf(current() ?? showing, props.output())} shown={shown} />
        </view>
      </view>
    );
  };
}

followScheme(desktop);
followKeys();
hideLayer();

const mainOutput = () => outputs().find((output) => output.main)?.name ?? "";

render(() => (
  <view class="w-full h-full">
    <Pill output={mainOutput} measure />
    <For each={() => outputs().filter((output) => !output.main)} by={(output) => output.id}>
      {(output) => (
        <cover output={output().id} class="w-full h-full">
          <Pill output={() => output().name} />
        </cover>
      )}
    </For>
  </view>
));
