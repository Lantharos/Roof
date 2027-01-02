import { after, createEffect, createMemo, createSignal, onCleanup, onKey, onModifiers } from "@lantharos/adler";
import { controlToplevel, measureToplevels, shortcut, toplevels, type LayerPlace } from "@lantharos/adler/shell";

import { accent } from "../../../../../../../app/look/accent.ts";
import { hasModifiers, holdsAny, modifiersOf } from "../../../../../../../app/input/held.ts";
import { desktop } from "../../../feeds.ts";
import { switchableWindows } from "../switchable.ts";

const BORDER = 5;
const NO_MODIFIERS_MS = 1500;

const [ids, setIds] = createSignal<number[]>([]);
const [chosen, setChosen] = createSignal(0);
const highlighted = createMemo(() => {
  const id = ids()[chosen()];
  return toplevels().find((window) => window.id === id);
});
let mask = modifiersOf("");
let stopWaiting = () => {};

function close() {
  stopWaiting();
  setIds([]);
}

function waitWithoutModifiers() {
  stopWaiting();
  if (!hasModifiers(mask)) stopWaiting = after(NO_MODIFIERS_MS, finish);
}

function finish() {
  const window = highlighted();
  close();
  if (window) controlToplevel(window.id, "activate");
}

function start(step: number, accelerator: string, sameApp: boolean) {
  const count = ids().length;
  if (count) {
    setChosen((chosen() + step + count) % count);
    return waitWithoutModifiers();
  }
  const listed = switchableWindows(sameApp);
  if (listed.length === 0) return;
  measureToplevels();
  setIds(listed.map((window) => window.id));
  setChosen(step > 0 ? Math.min(1, listed.length - 1) : listed.length - 1);
  mask = modifiersOf(accelerator);
  waitWithoutModifiers();
}

export function followCycler() {
  onModifiers((held) => {
    if (ids().length && hasModifiers(mask) && !holdsAny(mask, held)) finish();
  });
  onKey((key) => {
    if (ids().length && key.key === "Escape") close();
  });
  const keys = createMemo(() => {
    const known = desktop()?.keys;
    return JSON.stringify([known?.cycleWindows ?? [], known?.cycleWindowsBackward ?? [], known?.cycleGroup ?? [], known?.cycleGroupBackward ?? []]);
  });
  createEffect(() => {
    const [forward, backward, group, groupBackward] = JSON.parse(keys()) as string[][];
    const bindings: [string[], number, boolean][] = [
      [forward!, 1, false],
      [backward!, -1, false],
      [group!, 1, true],
      [groupBackward!, -1, true],
    ];
    for (const [accelerators, step, sameApp] of bindings) {
      for (const accelerator of accelerators) onCleanup(shortcut(accelerator, { pressed: () => start(step, accelerator, sameApp) }));
    }
  });
}

export function Cycler() {
  const place = (): LayerPlace => ({
    output: highlighted()?.place?.output,
    level: "overlay",
    anchor: ["top", "right", "bottom", "left"],
    width: 0,
    height: 0,
    input: false,
    keyboard: "exclusive",
    exclusiveZone: -1,
  });
  const open = createMemo(() => ids().length > 0);
  return () =>
    open() && (
      <layer class="w-full h-full" place={place}>
        {() => {
          const window = highlighted();
          const box = window?.place;
          if (!window || !box) return null;
          return [
            <view style={{ position: "absolute", inset: [box.y - BORDER, null, null, box.x - BORDER], width: box.width + 2 * BORDER, height: box.height + 2 * BORDER, borderWidth: BORDER, borderColor: accent.primary }} />,
            <preview toplevel={window.id} style={{ position: "absolute", inset: [box.y, null, null, box.x], width: box.width, height: box.height }} />,
          ];
        }}
      </layer>
    );
}
