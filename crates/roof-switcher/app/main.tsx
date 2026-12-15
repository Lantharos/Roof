import { activateInputSource, after, createEffect, createMemo, createSignal, For, hideLayer, onCleanup, onKey, onModifiers, render, shortcut, showLayer, tw } from "@lantharos/adler";

import { listed, type Layout } from "../../../app/layouts.ts";
import { followScheme } from "../../../app/scheme.ts";
import { desktop } from "./feeds.ts";
import { holdsAny, modifiersOf } from "../../../app/held.ts";
import { followRecent, recent } from "./recent.ts";

const HEIGHT = 128;
const POPUP_DELAY_MS = 150;
const item = tw("min-w-[124px] h-28 px-4 flex-col items-center justify-center gap-2 rounded-[14px]");
const chosen = tw("min-w-[124px] h-28 px-4 flex-col items-center justify-center gap-2 rounded-[14px] bg-fill-20");
const box = tw("flex gap-1 p-2 rounded-[22px] glass bg-glass-deep border border-ink/10 starting:opacity-0");

followScheme(desktop);
followRecent();
hideLayer();

const [items, setItems] = createSignal<Layout[]>([]);
const [selected, setSelected] = createSignal(0);
const [visible, setVisible] = createSignal(false);
let open = false;
let mask = modifiersOf("");
let cancelShowing = () => {};

function close() {
  cancelShowing();
  open = false;
  setVisible(false);
  hideLayer();
}

function finish() {
  const layout = items()[selected()];
  close();
  if (layout) activateInputSource(layout.index);
}

function choose(layout: Layout) {
  setSelected(items().indexOf(layout));
  finish();
}

function move(step: number) {
  const count = items().length;
  setSelected((selected() + step + count) % count);
}

function start(step: number, accelerator: string) {
  if (open) return move(step);
  const available = listed(desktop()?.layoutNames);
  const ordered = recent().flatMap((name) => available.filter((layout) => layout.layout === name));
  if (ordered.length < 2) return;
  setItems(ordered);
  setSelected(step > 0 ? 1 : ordered.length - 1);
  mask = modifiersOf(accelerator);
  if (!Object.values(mask).some(Boolean)) return finish();
  open = true;
  showLayer(0, HEIGHT);
  cancelShowing = after(POPUP_DELAY_MS, () => setVisible(true));
}

onModifiers((held) => {
  if (open && !holdsAny(mask, held)) finish();
});

onKey((key) => {
  if (!open) return;
  if (key.key === "Left") move(-1);
  else if (key.key === "Right") move(1);
  else if (key.key === "Escape") close();
  else if (key.key === "Return") finish();
});

const keys = createMemo(() => JSON.stringify([desktop()?.keys.nextLayout ?? [], desktop()?.keys.previousLayout ?? []]));
createEffect(() => {
  const [next, previous] = JSON.parse(keys()) as [string[], string[]];
  for (const [accelerators, step] of [[next, 1], [previous, -1]] as const) {
    for (const accelerator of accelerators) onCleanup(shortcut(accelerator, { pressed: () => start(step, accelerator) }));
  }
});

render(() => (
  <view class="w-full h-full items-center justify-center">
    {() =>
      visible() && (
        <view style={box}>
          <For each={items} by={(layout) => layout.layout}>
            {(layout) => (
              <view style={() => (items()[selected()]?.layout === layout().layout ? chosen : item)} onClick={() => choose(layout())}>
                <view class="text-[26px] font-semibold text-ink">{() => layout().short}</view>
                <view class="text-[13px] font-medium text-ink">{() => layout().name}</view>
              </view>
            )}
          </For>
        </view>
      )
    }
  </view>
));
