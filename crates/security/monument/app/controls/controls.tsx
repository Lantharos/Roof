import { createEffect, createSignal, symbol, tw, untrack, type Accessor, type Child } from "@lantharos/adler";

import { batterySvg, BATTERY_WIDTH } from "../../../../../app/session/battery.ts";
import { layoutEntries } from "../../../../../app/input/layouts.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { palette } from "../../../../../app/look/palette.ts";
import { battery } from "../feeds.ts";
import { accessibilityEntries } from "./accessibility.ts";
import { bindLayoutKeys, hasLayouts, LayoutLabel, layoutNames } from "./layouts.tsx";
import { LockMenu } from "./menu.tsx";

const EDGE = 34;
const BOTTOM = 24;
const BUTTON = 40;
const GAP = 10;
const MENU_GAP = 12;

const button = tw("h-10 min-w-10 px-3 items-center justify-center rounded-[10px] hover:bg-fill-10 active:bg-fill-14");
const opened = tw("h-10 min-w-10 px-3 items-center justify-center rounded-[10px] bg-fill-10 active:bg-fill-14");

export interface Control {
  face: () => Child;
  entries: () => MenuEntry[];
  shown?: () => boolean;
}

const glyph = (icon: string) => () => <image class="size-4" src={symbol(icon)} fit="contain" tint={palette["menu-ink"]} />;

function Battery() {
  return () => {
    const state = battery();
    return (
      state?.present && (
        <view class="h-10 px-2 items-center justify-center">
          <image style={{ width: BATTERY_WIDTH, height: 16 }} src={() => batterySvg(state)} fit="contain" />
        </view>
      )
    );
  };
}

export interface ControlsProps {
  before?: Control[];
  power: () => MenuEntry[];
  powerAsked: Accessor<unknown>;
}

export function Controls(props: ControlsProps) {
  bindLayoutKeys();
  const [open, setOpen] = createSignal<Control | null>(null);
  const power: Control = { face: glyph("system-shutdown"), entries: props.power };
  const controls: Control[] = [
    ...(props.before ?? []),
    { face: LayoutLabel, entries: () => layoutEntries(layoutNames(), true), shown: hasLayouts() },
    { face: glyph("preferences-desktop-accessibility"), entries: accessibilityEntries },
    power,
  ];
  createEffect(() => {
    if (props.powerAsked()) untrack(() => setOpen(power));
  });
  const slot = (control: Control) => controls.length - 1 - controls.indexOf(control);
  const toggle = (control: Control) => setOpen(open() === control ? null : control);
  const menuFor = (control: Control) => (
    <LockMenu entries={control.entries} onClose={() => setOpen(null)} right={EDGE + slot(control) * (BUTTON + GAP)} bottom={BOTTOM + BUTTON + MENU_GAP} />
  );
  return (
    <view class="absolute inset-0">
      <view class="absolute right-[34px] bottom-6 flex gap-2.5">
        <Battery />
        {controls.map(
          (control) => () =>
            (control.shown?.() ?? true) && (
              <view style={() => (open() === control ? opened : button)} onClick={() => toggle(control)}>
                {control.face()}
              </view>
            ),
        )}
      </view>
      {() => {
        const control = open();
        return control && menuFor(control);
      }}
    </view>
  );
}
