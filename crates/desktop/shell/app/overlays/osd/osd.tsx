import { after, createEffect, createMemo, createSignal, For, untrack } from "@lantharos/adler";
import { outputs, type LayerPlace, type Output } from "@lantharos/adler/shell";

import { FADE_MS, HIDE_MS, levelOf, Osd, OSD_GAP, shownOn, type Notice } from "../../../../../../app/controls/osd.tsx";
import { followDictation } from "./dictation/keys.ts";
import { DictationPill } from "./dictation/pill.tsx";
import { stage } from "./dictation/pill-state.ts";
import { notice } from "./feeds.ts";
import { followKeys } from "./keys.ts";

const ROOM: [number, number] = [640, 160];
const GAP = 8;

const [shown, setShown] = createSignal(false);
const [present, setPresent] = createSignal(false);
const [current, setCurrent] = createSignal<Notice | null>(null);
const [size, setSize] = createSignal<[number, number]>(ROOM);
let stopHiding = () => {};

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

const showing = createMemo(() => present() || stage() !== "hidden");

createEffect(() => {
  if (!showing()) setSize(ROOM);
});

function measured(width: number, height: number) {
  const fitted: [number, number] = [Math.ceil(width), Math.ceil(height)];
  const [shownWidth, shownHeight] = size();
  if (width && (fitted[0] !== shownWidth || fitted[1] !== shownHeight)) setSize(fitted);
}

function Pill(props: { output: () => string }) {
  const visible = createMemo(() => present() && shownOn(current()!, props.output()));
  return () => visible() && <Osd notice={() => current()!} level={() => levelOf(current()!, props.output())} shown={shown} />;
}

function place(output: Output): LayerPlace {
  const [width, height] = size();
  return { output: output.id, level: "overlay", anchor: ["bottom"], width, height, margin: [0, 0, OSD_GAP, 0], input: false };
}

function OsdLayer(props: { output: () => Output }) {
  return (
    <layer class="w-full h-full flex justify-center items-end" place={() => place(props.output())}>
      {props.output().main ? (
        <view class="shrink-0 flex-col items-center" style={{ gap: GAP }} onLayout={measured}>
          <DictationPill />
          <Pill output={() => props.output().name} />
        </view>
      ) : (
        <view class="shrink-0">
          <Pill output={() => props.output().name} />
        </view>
      )}
    </layer>
  );
}

export function followOsd() {
  followKeys();
  followDictation();
}

export function OsdLayers() {
  return () => showing() && <For each={outputs} by={(output) => output.id}>{(output) => <OsdLayer output={output} />}</For>;
}
