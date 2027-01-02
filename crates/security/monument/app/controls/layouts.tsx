import { createEffect, createMemo, onCleanup, type Accessor } from "@lantharos/adler";
import { shortcut } from "@lantharos/adler/shell";

import { current, cycle, switchable } from "../../../../../app/input/layouts.ts";
import { desktop } from "../feeds.ts";

export const layoutNames = () => desktop()?.layoutNames;

export function hasLayouts(): Accessor<boolean> {
  return switchable(layoutNames, true);
}

export function LayoutLabel() {
  return <view class="text-xs font-medium text-menu-ink">{() => current(layoutNames())?.short ?? ""}</view>;
}

export function bindLayoutKeys() {
  const keys = createMemo(() => JSON.stringify([desktop()?.keys.nextLayout ?? [], desktop()?.keys.previousLayout ?? []]));
  createEffect(() => {
    const [next, previous] = JSON.parse(keys()) as [string[], string[]];
    for (const [accelerators, step] of [[next, 1], [previous, -1]] as const) {
      for (const accelerator of accelerators) onCleanup(shortcut(accelerator, { pressed: () => cycle(step, true) }, { lockScreen: true }));
    }
  });
}
