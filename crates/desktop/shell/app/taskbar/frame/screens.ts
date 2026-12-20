import { boardShown } from "../../windows/board.ts";
import { createMemo, feed, inputMode, outputs, type Output } from "@lantharos/adler";

import { taskbarKeys } from "../../extensions/catalog.ts";
import { desktop, type TaskbarSettings } from "../../feeds.ts";
import { taskbarLayout, type TaskbarLayout } from "./layout.ts";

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
  return createMemo<TaskbarLayout | undefined>(() => {
    const chosen = JSON.parse(settings()) as TaskbarSettings | null;
    return chosen ? taskbarLayout(chosen, touch, JSON.parse(taskbarKeys())) : undefined;
  });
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
  if (bar && boardShown() && output === primaryOutput()?.id) return { ...bar, shown: false, startButton: true, edge: "bottom" as const, vertical: false };
  return bar;
}

export function workArea(screen: Output) {
  const { width, height } = screen;
  const bar = layout(screen.id);
  if (!bar?.shown || bar.autoHide !== "never" || !shownOutputs().includes(screen)) return { x: 0, y: 0, width, height };
  const { edge, reserved, vertical } = bar;
  return {
    x: edge === "left" ? reserved : 0,
    y: edge === "top" ? reserved : 0,
    width: vertical ? width - reserved : width,
    height: vertical ? height : height - reserved,
  };
}
