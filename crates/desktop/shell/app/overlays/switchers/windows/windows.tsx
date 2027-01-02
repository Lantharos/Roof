import { after, createEffect, createMemo, createSignal, For, onCleanup, onKey, onKeyRelease, onModifiers, onScroll, screen, tw } from "@lantharos/adler";
import { controlToplevel, shortcut, toplevels, type LayerPlace, type Toplevel } from "@lantharos/adler/shell";

import { hasModifiers, holdsAny, modifiersOf } from "../../../../../../../app/input/held.ts";
import { wheelSteps } from "../../../../../../../app/input/wheel.ts";
import { switchableWindows } from "../switchable.ts";
import { Card, type Size } from "./card.tsx";
import { desktop } from "./feeds.ts";

const PREVIEW: Size = { width: 224, height: 140 };
const CARD_CHROME = 24;
const CARD_GAP = 4;
const LIST_PADDING = 8;
const SCREEN_MARGIN = 32;
const HEIGHT = PREVIEW.height + 2 * LIST_PADDING + 2 * 10 + 24 + 8;
const POPUP_DELAY_MS = 150;
const HOVER_DELAY_MS = 500;
const NO_MODIFIERS_MS = 1500;
const FADE_MS = 150;

const list = tw("flex gap-1 p-2 rounded-[22px] glass bg-glass-deep border border-ink/10");
const fading = tw("flex gap-1 p-2 rounded-[22px] glass bg-glass-deep border border-ink/10 opacity-0");

const [ids, setIds] = createSignal<number[]>([]);
const windows = createMemo<Toplevel[]>(() => {
  const open = toplevels();
  return ids().flatMap((id) => open.filter((window) => window.id === id));
});
const [chosen, setChosen] = createSignal<number | undefined>(undefined);
const selected = createMemo(() => windows().findIndex((window) => window.id === chosen()));
let chosenIndex = 0;
const [shown, setShown] = createSignal(false);
const [opened, setOpened] = createSignal(false);
const [leaving, setLeaving] = createSignal(false);
const place = (): LayerPlace => ({ level: "overlay", anchor: ["left", "right"], width: 0, height: HEIGHT, keyboard: leaving() ? "none" : "exclusive", input: !leaving() });
let open = false;
let hovering = false;
let mask = modifiersOf("");
let held = new Set<string>();
const timers = { show: () => {}, hover: () => {}, noModifiers: () => {}, hide: () => {} };

const size = createMemo<Size>(() => {
  const count = Math.max(windows().length, 1);
  const room = screen().width - 2 * SCREEN_MARGIN - 2 * LIST_PADDING;
  const width = Math.min(PREVIEW.width, Math.floor(room / count) - CARD_CHROME - CARD_GAP);
  return { width, height: Math.round((width * PREVIEW.height) / PREVIEW.width) };
});

function select(index: number) {
  const listed = windows();
  chosenIndex = ((index % listed.length) + listed.length) % listed.length;
  setChosen(listed[chosenIndex]?.id);
}

function settleHover() {
  hovering = false;
  timers.hover();
  timers.hover = after(HOVER_DELAY_MS, () => (hovering = true));
}

function waitForModifiers() {
  timers.noModifiers();
  timers.noModifiers = after(NO_MODIFIERS_MS, finish);
}

function close() {
  if (!open) return;
  open = false;
  timers.show();
  timers.hover();
  timers.noModifiers();
  if (!shown()) return hide();
  setLeaving(true);
  timers.hide = after(FADE_MS, hide);
}

function hide() {
  setShown(false);
  setLeaving(false);
  setIds([]);
  setOpened(false);
}

function finish() {
  const window = windows()[selected()];
  if (window) controlToplevel(window.id, "activate");
  close();
}

function start(step: number, accelerator: string, sameApp: boolean) {
  if (open) return select(selected() + step);
  const listed = switchableWindows(sameApp);
  if (listed.length === 0) return;
  timers.hide();
  setLeaving(false);
  setIds(listed.map((window) => window.id));
  select(step < 0 ? listed.length - 1 : Math.min(1, listed.length - 1));
  mask = modifiersOf(accelerator);
  held = new Set();
  open = true;
  settleHover();
  if (!hasModifiers(mask)) waitForModifiers();
  setOpened(true);
  timers.show = after(POPUP_DELAY_MS, () => setShown(true));
}

function closeSelected() {
  const window = windows()[selected()];
  if (window && shown()) controlToplevel(window.id, "close");
}

function closesWindow(name: string, modifiers: Parameters<typeof holdsAny>[1]) {
  return (desktop()?.keys.closeInSwitcher ?? []).some((accelerator) => {
    const key = accelerator.replace(/<\w+>/g, "").toLowerCase();
    const needed = modifiersOf(accelerator);
    const exact = (Object.keys(needed) as (keyof typeof needed)[]).every((modifier) => needed[modifier] === modifiers[modifier]);
    return key === name.toLowerCase() && exact;
  });
}

export function followWindowSwitcher() {
  createEffect(() => {
    const listed = windows();
    if (!open) return;
    if (listed.length === 0) return close();
    const index = listed.findIndex((window) => window.id === chosen());
    if (index < 0) select(Math.min(chosenIndex, listed.length - 1));
    else chosenIndex = index;
  });

  onModifiers((modifiers) => {
    if (!open) return;
    if (hasModifiers(mask)) {
      if (!holdsAny(mask, modifiers)) finish();
    } else {
      waitForModifiers();
    }
  });

  onKey((key) => {
    if (!open) return;
    settleHover();
    const repeated = held.has(key.key);
    held.add(key.key);
    if (key.key === "Left") select(selected() - 1);
    else if (key.key === "Right") select(selected() + 1);
    else if (key.key === "Escape" || key.key === "Tab") return close();
    else if (key.key === "Return" || key.key === "KP_Enter" || key.key === "ISO_Enter" || key.key === "space") return finish();
    else if (!repeated && closesWindow(key.key, key)) closeSelected();
    else return;
    timers.show();
    setShown(true);
  });

  onKeyRelease((key) => held.delete(key.key));

  const wheel = wheelSteps((steps) => {
    settleHover();
    select(selected() + steps);
  });
  onScroll((delta, sideways) => {
    if (open) wheel(delta || sideways);
  });

  const keys = createMemo(() => {
    const known = desktop()?.keys;
    return JSON.stringify([known?.switchWindows ?? [], known?.switchWindowsBackward ?? [], known?.switchGroup ?? [], known?.switchGroupBackward ?? []]);
  });
  createEffect(() => {
    const [forward, backward, group, groupBackward] = JSON.parse(keys()) as string[][];
    const bindings = [
      [forward, 1, false],
      [backward, -1, false],
      [group, 1, true],
      [groupBackward, -1, true],
    ] as const;
    for (const [accelerators, step, sameApp] of bindings) {
      for (const accelerator of accelerators!) onCleanup(shortcut(accelerator, { pressed: () => start(step, accelerator, sameApp) }, { repeats: true }));
    }
  });
}

export function WindowSwitcher() {
  return () =>
    opened() && (
      <layer class="w-full h-full items-center justify-center" place={place}>
        <view class="w-full h-full items-center justify-center" onClick={close}>
          {() =>
            shown() && (
              <view style={() => (leaving() ? fading : list)}>
                <For each={windows} by={(window) => window.id}>
                  {(window) => (
                    <Card
                      window={window}
                      size={size}
                      selected={() => chosen() === window().id}
                      onClick={() => {
                        setChosen(window().id);
                        finish();
                      }}
                      onHover={() => {
                        if (hovering) setChosen(window().id);
                      }}
                    />
                  )}
                </For>
              </view>
            )
          }
        </view>
      </layer>
    );
}
