import { after, createEffect, createMemo, onCleanup, shortcut, untrack } from "@lantharos/adler";

import { dictationSettings, speech } from "../feeds.ts";
import { begin, cancel, end, hear, toggle } from "./session.ts";

const HOLD_MS = 300;

let down = false;
let holding = false;
let stopWaiting = () => {};

function pressed() {
  if (down) return;
  down = true;
  stopWaiting = after(HOLD_MS, () => {
    holding = true;
    begin("hold");
  });
}

function letGo(finished: () => void) {
  if (!down) return;
  down = false;
  stopWaiting();
  if (holding) {
    holding = false;
    finished();
  } else if (finished === end) {
    toggle();
  }
}

export function followDictation() {
  const accelerators = createMemo(() => JSON.stringify(dictationSettings()?.dictate ?? []));
  createEffect(() => {
    for (const accelerator of JSON.parse(accelerators()) as string[]) {
      onCleanup(shortcut(accelerator, { pressed, released: () => letGo(end), cancelled: () => letGo(cancel) }));
    }
  });
  createEffect(() => {
    const heard = speech();
    if (heard) untrack(() => heard.forEach(hear));
  });
}
