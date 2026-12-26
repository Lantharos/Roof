import { boardShown, setBoard } from "./windows/board.ts";
import { closeStart } from "./start/state.ts";
import { togglePicker } from "./pickers/pickers.tsx";
import { createEffect, createMemo, feed, launch, onCleanup, shortcut, untrack, type ShortcutHandlers, type ShortcutOptions } from "@lantharos/adler";

import { open as openScreenshot, snapScreen, snapWindow, toggleRecording } from "./overlays/screenshot/state.ts";
import { focusBanner } from "./panels/notifications/queue.ts";
import { center, quick } from "./panels/frame/status.ts";
import { desktop, locked, type Keys } from "./feeds.ts";
import { openSystemMonitor } from "./taskbar/menu.ts";
import { toggleStart } from "./start/start.tsx";
import { toggleDesktop } from "./taskbar/hiding/peek.ts";

function bind(accelerators: string[], handlers: ShortcutHandlers, options?: ShortcutOptions) {
  for (const accelerator of accelerators) onCleanup(shortcut(accelerator, handlers, options));
}

export function bindShortcuts() {
  let lastTap = -Infinity;
  function startKey() {
    const now = Date.now();
    if (desktop()?.board && now - lastTap < 250) {
      lastTap = -Infinity;
      closeStart();
      setBoard(!boardShown());
      return;
    }
    lastTap = now;
    toggleStart();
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
    bind(chosen.start, { released: startKey });
    bind(chosen.focusNotification, { pressed: focusBanner });
    bind(chosen.notifications, { pressed: center.toggle });
    bind(chosen.quick, { pressed: quick.toggle });
    bind(chosen.search, { pressed: toggleStart });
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
