import { createEffect, createMemo, onCleanup, shortcut, type ShortcutHandlers } from "@lantharos/adler";

import { center } from "./center/center.tsx";
import { desktop, type Keys } from "./feeds.ts";
import { quick } from "./quick/quick.tsx";
import { lockScreen } from "./start/launch.ts";
import { toggleStart } from "./start/start.tsx";

function bind(accelerators: string[], handlers: ShortcutHandlers) {
  for (const accelerator of accelerators) onCleanup(shortcut(accelerator, handlers));
}

export function bindShortcuts() {
  const keys = createMemo(() => JSON.stringify(desktop()?.keys ?? null));
  createEffect(() => {
    const chosen = JSON.parse(keys()) as Keys | null;
    if (!chosen) return;
    bind(chosen.start, { released: toggleStart });
    bind(chosen.notifications, { pressed: center.toggle });
    bind(chosen.quick, { pressed: quick.toggle });
    bind(chosen.lock, { pressed: lockScreen });
  });
}
