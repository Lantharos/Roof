import { createEffect, createMemo, createSignal, post } from "@lantharos/adler";

import { desktop, field } from "./feeds.ts";
import { purposeName } from "./hints.ts";

const [chosen, setChosen] = createSignal<string | null>(null);

export const group = () => {
  const layouts = desktop()?.layouts ?? [];
  const picked = chosen();
  return picked && layouts.includes(picked) ? picked : (layouts[0] ?? "us");
};

export const chooseGroup = setChosen;

export function followLayout() {
  const purpose = createMemo(() => purposeName(field()?.purpose ?? 0));
  const current = createMemo(() => group());
  createEffect(() => post("layout", { group: current(), purpose: purpose() }));
}

export function groupLabel(name: string): string {
  const [layout, variant] = name.split("+");
  const short = layout.toUpperCase();
  return variant ? `${short} ${variant[0].toUpperCase()}${variant.slice(1)}` : short;
}
