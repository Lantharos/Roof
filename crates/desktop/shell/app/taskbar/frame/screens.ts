import { boardShown } from "../../windows/board.ts";
import { createMemo, inputMode } from "@lantharos/adler";
import { feed, outputs, type Output } from "@lantharos/adler/shell";

import { absentKeys, taskbarKeys } from "../../extensions/catalog.ts";
import { desktop, type TaskbarSettings } from "../../feeds.ts";
import { taskbarLayout, type Bar, type TaskbarLayout } from "./layout.ts";
import type { Edge } from "./model.ts";

interface Monitors {
  primary: string;
  direct: Record<string, string>;
  builtIn: string[];
  mirrored: string[];
}

const monitors = feed<Monitors>("monitors");

export const primaryOutput = createMemo(() => {
  const all = outputs();
  const primary = monitors()?.primary;
  return all.find((output) => output.name === primary) ?? all.find((output) => output.main) ?? all[0];
});

export const shownOutputs = createMemo<Output[]>(() => {
  const all = outputs();
  return desktop()?.taskbar.displays === "primary" ? all.filter((output) => output === primaryOutput()) : all;
});

const settings = createMemo(() => JSON.stringify(desktop()?.taskbar ?? null));
const tablet = createMemo(() => inputMode().tablet);

function layouts(touch: boolean) {
  const laid = createMemo(() => {
    const chosen = JSON.parse(settings()) as TaskbarSettings | null;
    return JSON.stringify(chosen && taskbarLayout(chosen, touch, JSON.parse(taskbarKeys()), JSON.parse(absentKeys())));
  });
  return createMemo(() => (JSON.parse(laid()) as TaskbarLayout | null) ?? undefined);
}

const regularBar = layouts(false);
const touchBar = layouts(true);

function usesTouch(output: Output) {
  const displays = monitors();
  if (!displays) return tablet();
  if (displays.mirrored.includes(output.name)) return false;
  if (displays.builtIn.includes(output.name)) return tablet();
  const key = displays.direct[output.name];
  if (key !== undefined) return !desktop()?.taskbar.touchOff.includes(key);
  return tablet() && !displays.builtIn.length && !Object.keys(displays.direct).length && output === primaryOutput();
}

const touchOutputs = createMemo(() => new Set(outputs().filter(usesTouch).map((output) => output.id)));

export function layout(output = primaryOutput()?.id) {
  const bar = touchOutputs().has(output) ? touchBar() : regularBar();
  if (bar && boardShown()) return { ...bar, shown: false, startButton: true, bars: [], main: { ...bar.main, edge: "bottom" as const, vertical: false } };
  return bar;
}

export function barOn(output: number, edge: Edge): Bar | undefined {
  return layout(output)?.bars.find((bar) => bar.edge === edge);
}

export function workArea(screen: Output) {
  const { width, height } = screen;
  const taken = { top: 0, bottom: 0, left: 0, right: 0 };
  if (shownOutputs().includes(screen)) {
    for (const bar of layout(screen.id)?.bars ?? []) if (bar.autoHide === "never") taken[bar.edge] = bar.reserved;
  }
  return { x: taken.left, y: taken.top, width: width - taken.left - taken.right, height: height - taken.top - taken.bottom };
}
