import { createMemo, inputMode, outputs, type Output } from "@lantharos/adler";

import { taskbarKeys } from "../../extensions/catalog.ts";
import { desktop, type TaskbarSettings } from "../../feeds.ts";
import { taskbarLayout, type TaskbarLayout } from "./layout.ts";

export const shownOutputs = createMemo<Output[]>(() => {
  const all = outputs();
  return desktop()?.taskbar.displays === "primary" ? all.filter((output) => output.main) : all;
});

export const primaryOutput = createMemo(() => outputs().find((output) => output.main) ?? outputs()[0]);

const settings = createMemo(() => JSON.stringify(desktop()?.taskbar ?? null));
const tablet = createMemo(() => inputMode().tablet);

export const layout = createMemo<TaskbarLayout | undefined>(() => {
  const chosen = JSON.parse(settings()) as TaskbarSettings | null;
  return chosen ? taskbarLayout(chosen, tablet(), JSON.parse(taskbarKeys())) : undefined;
});

export function workArea(screen: Output) {
  const { width, height } = screen;
  const bar = layout();
  if (!bar?.shown || bar.autoHide !== "never" || !shownOutputs().includes(screen)) return { x: 0, y: 0, width, height };
  const { edge, reserved, vertical } = bar;
  return {
    x: edge === "left" ? reserved : 0,
    y: edge === "top" ? reserved : 0,
    width: vertical ? width - reserved : width,
    height: vertical ? height : height - reserved,
  };
}
