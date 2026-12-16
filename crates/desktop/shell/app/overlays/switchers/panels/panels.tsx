import { after, controlToplevel, createEffect, createMemo, createSignal, For, onCleanup, onKey, onModifiers, shortcut, symbol, tw, untrack, type LayerPlace } from "@lantharos/adler";

import { hasModifiers, holdsAny, modifiersOf } from "../../../../../../../app/held.ts";
import { t } from "../../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../../app/palette.ts";
import { desktop } from "../../../feeds.ts";
import { focusFirst } from "../../../taskbar/keyboard/focus.ts";
import { primaryOutput } from "../../../taskbar/frame/screens.ts";
import { switchableWindows } from "../switchable.ts";

interface Panel {
  key: string;
  label: string;
  icon: string;
  focus: () => void;
}

const ICON = 96;
const POPUP_DELAY_MS = 150;
const NO_MODIFIERS_MS = 1500;
const HEIGHT = ICON + 72;
const item = tw("flex-col items-center gap-2 p-4 rounded-[14px]");
const chosenItem = tw("flex-col items-center gap-2 p-4 rounded-[14px] bg-fill-20");
const box = tw("flex gap-1 p-2 rounded-[22px] glass bg-glass-deep border border-ink/10 starting:opacity-0");

const PLACE: LayerPlace = { level: "overlay", anchor: ["left", "right"], width: 0, height: HEIGHT, keyboard: "exclusive" };

const [open, setOpen] = createSignal(false);
const [visible, setVisible] = createSignal(false);
const [selected, setSelected] = createSignal(0);
let mask = modifiersOf("");
const timers = { show: () => {}, noModifiers: () => {} };

function close() {
  timers.show();
  timers.noModifiers();
  setOpen(false);
  setVisible(false);
}

function waitWithoutModifiers() {
  timers.noModifiers();
  if (!hasModifiers(mask)) timers.noModifiers = after(NO_MODIFIERS_MS, finish);
}

function panels(): Panel[] {
  return [
    {
      key: "windows",
      label: t("ctrl-alt-tab-windows"),
      icon: "focus-windows",
      focus: () => {
        const window = switchableWindows(false)[0];
        if (window) controlToplevel(window.id, "activate");
      },
    },
    {
      key: "taskbar",
      label: t("ctrl-alt-tab-panel"),
      icon: "view-grid",
      focus: () => {
        const output = untrack(primaryOutput);
        if (output) focusFirst(output.id, false);
      },
    },
  ];
}

function move(step: number) {
  const count = panels().length;
  setSelected((selected() + step + count) % count);
  waitWithoutModifiers();
}

function finish() {
  const panel = panels()[selected()];
  close();
  panel?.focus();
}

function start(step: number, accelerator: string) {
  if (open()) return move(step);
  setSelected(step > 0 ? 0 : panels().length - 1);
  mask = modifiersOf(accelerator);
  setOpen(true);
  waitWithoutModifiers();
  timers.show = after(POPUP_DELAY_MS, () => setVisible(true));
}

export function followPanelSwitcher() {
  onModifiers((held) => {
    if (open() && hasModifiers(mask) && !holdsAny(mask, held)) finish();
  });
  onKey((key) => {
    if (!open()) return;
    if (key.key === "Left") move(-1);
    else if (key.key === "Right") move(1);
    else if (key.key === "Escape") close();
    else if (key.key === "Return") finish();
  });
  const keys = createMemo(() => JSON.stringify([desktop()?.keys.switchPanels ?? [], desktop()?.keys.switchPanelsBackward ?? []]));
  createEffect(() => {
    const [forward, backward] = JSON.parse(keys()) as [string[], string[]];
    for (const [accelerators, step] of [[forward, 1], [backward, -1]] as const) {
      for (const accelerator of accelerators) onCleanup(shortcut(accelerator, { pressed: () => start(step, accelerator) }));
    }
  });
}

export function PanelSwitcher() {
  const listed = createMemo(panels);
  return () =>
    open() && (
      <layer class="w-full h-full items-center justify-center" place={PLACE}>
        {() =>
          visible() && (
            <view style={box}>
              <For each={listed} by={(panel) => panel.key}>
                {(panel) => (
                  <view style={() => (listed()[selected()]?.key === panel().key ? chosenItem : item)} onClick={() => (setSelected(listed().indexOf(panel())), finish())}>
                    <image style={{ width: ICON, height: ICON }} src={symbol(panel().icon)} fit="contain" tint={palette.ink} />
                    <view class="text-[13px] font-medium text-ink">{() => panel().label}</view>
                  </view>
                )}
              </For>
            </view>
          )
        }
      </layer>
    );
}
