import { after, createEffect, createMemo, createSignal, For, onCleanup, onKey, onModifiers, symbol, tw, untrack } from "@lantharos/adler";
import { controlToplevel, feed, post, shortcut, type LayerPlace } from "@lantharos/adler/shell";

import { hasModifiers, holdsAny, modifiersOf } from "../../../../../../../app/input/held.ts";
import { t } from "../../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../../app/look/palette.ts";
import { desktop } from "../../../feeds.ts";
import { focusedEntry, focusFirst, leaveFocus } from "../../../taskbar/keyboard/focus.ts";
import { primaryOutput } from "../../../taskbar/frame/screens.ts";
import { switchableWindows } from "../switchable.ts";
import { isEnter } from "../../../../../../../app/input/keys.ts";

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

type Mode = "panels" | "displays";
type DisplayChoice = "mirror" | "join" | "external-only" | "built-in-only";
const monitors = feed<{ serial: number; choices: DisplayChoice[]; current: DisplayChoice }>("monitors");
const [open, setOpen] = createSignal<Mode | null>(null);
const [visible, setVisible] = createSignal(false);
const [selected, setSelected] = createSignal(0);
let mask = modifiersOf("");
const timers = { show: () => {}, noModifiers: () => {} };

function close() {
  timers.show();
  timers.noModifiers();
  setOpen(null);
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
        leaveFocus();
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
        if (output) focusFirst(output.id);
      },
    },
  ];
}

function displays(): Panel[] {
  const state = monitors();
  if (!state) return [];
  const labels = {
    mirror: t("switch-monitor-mirror"),
    join: t("switch-monitor-join"),
    "external-only": t("switch-monitor-external-only"),
    "built-in-only": t("switch-monitor-built-in-only"),
  };
  return state.choices.map((choice) => ({
    key: choice,
    label: labels[choice],
    icon: `shell-display-${choice === "join" ? "extend-all" : choice}`,
    focus: () => post("switch-monitor", { serial: state.serial, choice }),
  }));
}

const listed = createMemo(() => open() === "displays" ? displays() : panels());

function move(step: number) {
  const count = listed().length;
  setSelected((selected() + step + count) % count);
  waitWithoutModifiers();
}

function finish() {
  const panel = listed()[selected()];
  close();
  panel?.focus();
}

function start(mode: Mode, step: number, accelerator: string) {
  if (open() === mode) return move(step);
  const items = mode === "displays" ? displays() : panels();
  if (!items.length) return;
  if (open()) close();
  const active = mode === "displays" ? monitors()?.current : focusedEntry() ? "taskbar" : "windows";
  const current = items.findIndex((panel) => panel.key === active);
  setSelected((current + step + items.length) % items.length);
  mask = modifiersOf(accelerator);
  setOpen(mode);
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
    else if (isEnter(key)) finish();
  });
  createEffect(() => {
    monitors();
    if (untrack(open) === "displays") close();
  });
  const keys = createMemo(() => JSON.stringify([desktop()?.keys.switchPanels ?? [], desktop()?.keys.switchPanelsBackward ?? [], desktop()?.keys.switchMonitor ?? []]));
  createEffect(() => {
    const [forward, backward, monitor] = JSON.parse(keys()) as [string[], string[], string[]];
    for (const [accelerators, mode, step] of [[forward, "panels", 1], [backward, "panels", -1], [monitor, "displays", 1]] as const) {
      for (const accelerator of accelerators) onCleanup(shortcut(accelerator, { pressed: () => start(mode, step, accelerator) }));
    }
  });
}

export function PanelSwitcher() {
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
