import { app, createSignal, launch, tw } from "@lantharos/adler";

import { current, cycle, layoutEntries, listed, switchable } from "../../../../app/layouts.ts";
import type { LayoutName } from "../../../../app/layouts.ts";
import type { MenuEntry } from "../../../../app/menu/entries.ts";
import { Menu } from "../../../../app/menu/menu.tsx";
import { WHEEL_NOTCH, wheelSteps } from "../../../../app/wheel.ts";
import { openSettings } from "../quick/state.ts";
import { desktop } from "../feeds.ts";

const KEYS_APP = "com.lantharos.keys";
const button = tw("group h-10 flex items-center px-2 rounded-xl hover:bg-hover active:bg-pressed");
const openButton = tw("group h-10 flex items-center px-2 rounded-xl bg-pressed");

function extras(layout: string | undefined): MenuEntry[] {
  const keys = layout && app(KEYS_APP).launchable;
  return [
    ...(keys ? [{ label: "Show keyboard layout", run: () => launch(KEYS_APP, [`kestrel-keys:view/${encodeURIComponent(layout)}`]) }] : []),
    { label: "Keyboard settings", run: () => openSettings("input") },
  ];
}

function shownLayout(names: LayoutName[] | undefined): string | undefined {
  const active = current(names);
  return active?.type === "xkb" ? active.id : listed(names, true)[0]?.id;
}

export function Layouts() {
  const [open, setOpen] = createSignal(false);
  const names = () => desktop()?.layoutNames;
  const scrolled = wheelSteps(cycle, WHEEL_NOTCH);
  const shown = switchable(names);
  return () =>
    shown() && (
      <view style={() => (open() ? openButton : button)} onClick={() => setOpen(!open())} onScroll={scrolled}>
        <view class="text-xs font-medium text-ink group-active:squeeze">{() => current(names())?.short ?? ""}</view>
        {() => open() && <Menu entries={() => [...layoutEntries(names()), "separator", ...extras(shownLayout(names()))]} onClose={() => setOpen(false)} />}
      </view>
    );
}
