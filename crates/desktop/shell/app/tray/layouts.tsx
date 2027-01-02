import { createSignal } from "@lantharos/adler";
import { app, inputSources, launch } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { current, cycle, layoutEntries, listed, switchable } from "../../../../../app/input/layouts.ts";
import type { LayoutName } from "../../../../../app/input/layouts.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import type { MenuProps } from "../../../../../app/menu/menu.tsx";
import { wheelSteps } from "../../../../../app/input/wheel.ts";
import { openSettings } from "../panels/quick/state.ts";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { BarMenu } from "../taskbar/frame/edge.tsx";
import { TrayButton } from "./button.tsx";
import { modeSymbol, propertyEntries } from "./properties.ts";
import { desktop } from "../feeds.ts";

const KEYBOARDS_APP = "com.lantharos.keyboards";

function extras(layout: string | undefined): MenuEntry[] {
  const canShowLayout = layout && app(KEYBOARDS_APP).launchable;
  return [
    ...(canShowLayout ? [{ label: t("taskbar-show-keyboard-layout"), run: () => launch(KEYBOARDS_APP, [`luft-keyboards:view/${encodeURIComponent(layout)}`]) }] : []),
    { label: t("taskbar-keyboard-settings"), run: () => openSettings("input") },
  ];
}

function entries(names: LayoutName[] | undefined): MenuEntry[] {
  const properties = propertyEntries(inputSources()?.properties ?? []);
  return [
    ...layoutEntries(names),
    ...(properties.length ? ["separator" as const, ...properties] : []),
    "separator",
    ...extras(shownLayout(names)),
  ];
}

function shownLayout(names: LayoutName[] | undefined): string | undefined {
  const active = current(names);
  return active?.type === "xkb" ? active.id : listed(names, true)[0]?.id;
}

export function Layouts({ side, slot }: Pick<MenuProps, "side"> & { slot: Slot }) {
  const [open, setOpen] = createSignal(false);
  const names = () => desktop()?.layoutNames;
  const scrolled = wheelSteps(cycle);
  const switches = switchable(names);
  const shown = () => switches() || (inputSources()?.properties.length ?? 0) > 0;
  return () =>
    shown() && (
      <TrayButton slot={slot} name="layouts" order={4} label={() => current(names())?.name ?? t("taskbar-keyboard-settings")} side={side} open={open}
        press={() => setOpen(!open())} onScroll={scrolled}>
        <view class="text-xs font-medium text-ink group-active:squeeze">{() => modeSymbol(inputSources()?.properties ?? []) ?? current(names())?.short ?? ""}</view>
        {() => open() && <BarMenu slot={slot} side={side} entries={() => entries(names())} onClose={() => setOpen(false)} />}
      </TrayButton>
    );
}
