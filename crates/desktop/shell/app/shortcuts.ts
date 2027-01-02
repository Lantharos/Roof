import { boardShown, setBoard } from "./windows/board.ts";
import { closeStart, start } from "./start/state.ts";
import { togglePicker } from "./pickers/pickers.tsx";
import { createEffect, createMemo, onCleanup, untrack } from "@lantharos/adler";
import { feed, launch, outputs, shortcut, type ShortcutHandlers, type ShortcutOptions } from "@lantharos/adler/shell";

import { open as openScreenshot, snapScreen, snapWindow, toggleRecording } from "./overlays/screenshot/state.ts";
import { focusBanner } from "./panels/notifications/queue.ts";
import { center, quick } from "./panels/frame/status.ts";
import { opened, type Panel } from "./panels/frame/panel.ts";
import { panelOutput, usePanelsOn } from "./taskbar/frame/anchors.ts";
import { desktop, locked, type Keys } from "./feeds.ts";
import { openSystemMonitor } from "./taskbar/menu.ts";
import { toggleStart } from "./start/start.tsx";
import { toggleDesktop } from "./taskbar/hiding/peek.ts";

function bind(accelerators: string[], handlers: ShortcutHandlers, options?: ShortcutOptions) {
  for (const accelerator of accelerators) onCleanup(shortcut(accelerator, handlers, options));
}

function toggleOn(name: string | undefined, panel: Panel, toggle = panel.toggle) {
  const before = panelOutput();
  const output = outputs().find((candidate) => candidate.name === name);
  if (output) usePanelsOn(output.id);
  if (opened(panel) && panelOutput() !== before) return;
  toggle();
}

export function bindShortcuts() {
  let lastTap = -Infinity;
  let pointerOutput: string | undefined;
  function startKey() {
    const now = Date.now();
    if (desktop()?.board && now - lastTap < 250) {
      lastTap = -Infinity;
      closeStart();
      setBoard(!boardShown());
      return;
    }
    lastTap = now;
    toggleOn(pointerOutput, start, toggleStart);
  }
  const pen = feed<{ actions: string[] }>("pen-actions");
  createEffect(() => {
    const update = pen();
    if (!update || untrack(locked)) return;
    untrack(() => {
      for (const action of update.actions) {
        if (action === "start") toggleStart();
        if (action === "notes") launch("com.lantharos.heft.desktop");
        if (action === "screenshot") openScreenshot();
      }
    });
  });

  const keys = createMemo(() => JSON.stringify(desktop()?.keys ?? null));
  createEffect(() => {
    const chosen = JSON.parse(keys()) as Keys | null;
    if (!chosen) return;
    bind(chosen.start, { pressed: (output) => (pointerOutput = output), released: startKey });
    bind(chosen.focusNotification, { pressed: focusBanner });
    bind(chosen.notifications, { pressed: (output) => toggleOn(output, center) });
    bind(chosen.quick, { pressed: (output) => toggleOn(output, quick) });
    bind(chosen.search, { pressed: (output) => toggleOn(output, start, toggleStart) });
    bind(chosen.showDesktop, { pressed: toggleDesktop });
    bind(chosen.clipboard, { pressed: () => togglePicker("clipboard") });
    bind(chosen.emoji, { pressed: () => togglePicker("emoji") });
    bind(chosen.systemMonitor, { pressed: openSystemMonitor });
    bind(chosen.screenshotUi, { pressed: () => openScreenshot() }, { lockScreen: true });
    bind(chosen.screenRecordingUi, { pressed: toggleRecording });
    bind(chosen.screenshotWindow, { pressed: snapWindow });
    bind(chosen.screenshot, { pressed: snapScreen }, { lockScreen: true });
  });
}
