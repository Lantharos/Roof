import { activateInputSource, createMemo, inputSources, type Accessor } from "@lantharos/adler";

import type { MenuEntry } from "./menu/entries.ts";

export interface LayoutName {
  layout: string;
  name: string;
  short: string;
}

export interface Layout extends LayoutName {
  index: number;
}

export function listed(names: LayoutName[] | undefined): Layout[] {
  return (inputSources()?.layouts ?? []).map((layout, index) => {
    const named = names?.find((candidate) => candidate.layout === layout);
    return { index, layout, name: named?.name ?? layout, short: named?.short ?? layout.split("+")[0]!.toUpperCase() };
  });
}

export function switchable(names: Accessor<LayoutName[] | undefined>): Accessor<boolean> {
  return createMemo(() => listed(names()).length > 1);
}

export function current(names: LayoutName[] | undefined): Layout | undefined {
  const index = inputSources()?.current;
  return listed(names).find((layout) => layout.index === index);
}

export function cycle(step: number) {
  const sources = inputSources();
  if (!sources || sources.layouts.length < 2) return;
  const count = sources.layouts.length;
  activateInputSource((sources.current + step + count) % count);
}

export function layoutEntries(names: LayoutName[] | undefined): MenuEntry[] {
  const active = inputSources()?.current;
  return listed(names).map((layout) => ({
    label: layout.name,
    detail: layout.short,
    checked: layout.index === active,
    run: () => activateInputSource(layout.index),
  }));
}
