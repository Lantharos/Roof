import { createEffect, createMemo, onCleanup, shortcut, type ShortcutHandlers, type ShortcutOptions } from "@lantharos/adler";

import { open as openScreenshot, snapScreen, snapWindow, toggleRecording } from "./overlays/screenshot/state.ts";
import { center } from "./panels/center.tsx";
import { desktop, type Keys } from "./feeds.ts";
import { quick } from "./panels/quick/quick.tsx";
import { toggleStart } from "./start/start.tsx";

function bind(accelerators: string[], handlers: ShortcutHandlers, options?: ShortcutOptions) {
  for (const accelerator of accelerators) onCleanup(shortcut(accelerator, handlers, options));
}

export function bindShortcuts() {
  const keys = createMemo(() => JSON.stringify(desktop()?.keys ?? null));
  createEffect(() => {
    const chosen = JSON.parse(keys()) as Keys | null;
    if (!chosen) return;
    bind(chosen.start, { released: toggleStart });
    bind(chosen.notifications, { pressed: center.toggle });
    bind(chosen.quick, { pressed: quick.toggle });
    bind(chosen.search, { pressed: toggleStart });
    bind(chosen.screenshotUi, { pressed: () => openScreenshot() }, { lockScreen: true });
    bind(chosen.screenRecordingUi, { pressed: toggleRecording });
    bind(chosen.screenshotWindow, { pressed: snapWindow });
    bind(chosen.screenshot, { pressed: snapScreen }, { lockScreen: true });
  });
}
