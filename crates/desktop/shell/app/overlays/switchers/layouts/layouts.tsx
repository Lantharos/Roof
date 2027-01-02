import { after, createEffect, createMemo, createSignal, For, onCleanup, onKey, onModifiers, tw } from "@lantharos/adler";
import { activateInputSource, shortcut, type LayerPlace } from "@lantharos/adler/shell";

import { listed, type Source } from "../../../../../../../app/input/layouts.ts";
import { desktop } from "./feeds.ts";
import { hasModifiers, holdsAny, modifiersOf } from "../../../../../../../app/input/held.ts";
import { followRecentSources, recent } from "./recent.ts";
import { isEnter } from "../../../../../../../app/input/keys.ts";

const HEIGHT = 128;
const POPUP_DELAY_MS = 150;
const item = tw("min-w-[124px] h-28 px-4 flex-col items-center justify-center gap-2 rounded-[14px]");
const chosen = tw("min-w-[124px] h-28 px-4 flex-col items-center justify-center gap-2 rounded-[14px] bg-fill-20");
const box = tw("flex gap-1 p-2 rounded-[22px] glass bg-glass-deep border border-ink/10 starting:opacity-0");

const PLACE: LayerPlace = { level: "overlay", anchor: ["left", "right"], width: 0, height: HEIGHT, keyboard: "exclusive" };

const [items, setItems] = createSignal<Source[]>([]);
const [selected, setSelected] = createSignal(0);
const [visible, setVisible] = createSignal(false);
const [opened, setOpened] = createSignal(false);
let open = false;
let mask = modifiersOf("");
let cancelShowing = () => {};

function close() {
  cancelShowing();
  open = false;
  setVisible(false);
  setOpened(false);
}

function finish() {
  const source = items()[selected()];
  close();
  if (source) activateInputSource(source.index);
}

function choose(source: Source) {
  setSelected(items().indexOf(source));
  finish();
}

function move(step: number) {
  const count = items().length;
  setSelected((selected() + step + count) % count);
}

function start(step: number, accelerator: string) {
  if (open) return move(step);
  const available = listed(desktop()?.layoutNames);
  const ordered = recent().flatMap((key) => available.filter((source) => source.key === key));
  if (ordered.length < 2) return;
  setItems(ordered);
  setSelected(step > 0 ? 1 : ordered.length - 1);
  mask = modifiersOf(accelerator);
  if (!hasModifiers(mask)) return finish();
  open = true;
  setOpened(true);
  cancelShowing = after(POPUP_DELAY_MS, () => setVisible(true));
}

export function followLayoutSwitcher() {
  followRecentSources();
  onModifiers((held) => {
    if (open && !holdsAny(mask, held)) finish();
  });

  onKey((key) => {
    if (!open) return;
    if (key.key === "Left") move(-1);
    else if (key.key === "Right") move(1);
    else if (key.key === "Escape") close();
    else if (isEnter(key)) finish();
  });

  const keys = createMemo(() => JSON.stringify([desktop()?.keys.nextLayout ?? [], desktop()?.keys.previousLayout ?? []]));
  createEffect(() => {
    const [next, previous] = JSON.parse(keys()) as [string[], string[]];
    for (const [accelerators, step] of [[next, 1], [previous, -1]] as const) {
      for (const accelerator of accelerators) onCleanup(shortcut(accelerator, { pressed: () => start(step, accelerator) }));
    }
  });
}

export function LayoutSwitcher() {
  return () =>
    opened() && (
      <layer class="w-full h-full items-center justify-center" place={PLACE}>
        {() =>
          visible() && (
            <view style={box}>
              <For each={items} by={(source) => source.key}>
                {(source) => (
                  <view style={() => (items()[selected()]?.key === source().key ? chosen : item)} onClick={() => choose(source())}>
                    <view class="text-[26px] font-semibold text-ink">{() => source().short}</view>
                    <view class="text-[13px] font-medium text-ink">{() => source().name}</view>
                  </view>
                )}
              </For>
            </view>
          )
        }
      </layer>
    );
}
