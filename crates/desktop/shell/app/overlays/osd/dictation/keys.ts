import { after, createEffect, createMemo, onCleanup, untrack } from "@lantharos/adler";
import { launch, shortcut } from "@lantharos/adler/shell";

import { locked } from "../../../feeds.ts";
import { writeSetting } from "../../../panels/quick/state.ts";
import { toggleStart } from "../../../start/start.tsx";
import { dictationSettings, speech } from "../feeds.ts";
import { begin, cancel, end, hear, toggle } from "./session.ts";

const HOLD_MS = 300;
const COPILOT = ["<Shift><Super>F23", "<Shift><Super>XF86TouchpadOff", "XF86Assistant"];

function pressCopilot() {
  const key = dictationSettings()?.copilot;
  if (key?.press === "search") toggleStart();
  else if (key?.press === "app" && key.app) launch(key.app);
}

function bind(accelerator: string, source: "copilot" | "dictate") {
  const press = source === "copilot" ? pressCopilot : toggle;
  let stopWaiting = () => {};
  let phase: "up" | "pressed" | "waiting" | "holding" = "up";

  function pressed(_: string | undefined, consumeHeldModifiers: () => void) {
    if (phase !== "up" || locked()) return;
    if (source === "copilot") {
      const key = dictationSettings()?.copilot;
      if (!key?.seen) writeSetting("/com/lantharos/luft/copilot-key/seen", "true");
      if (key?.hold === false) {
        phase = "pressed";
        press();
        return;
      }
    }
    phase = "waiting";
    stopWaiting = after(HOLD_MS, () => {
      phase = !locked() && begin("hold") ? "holding" : "pressed";
      if (phase === "holding") consumeHeldModifiers();
    });
  }

  function release(cancelled: boolean) {
    const previous = phase;
    phase = "up";
    stopWaiting();
    if (previous === "holding") {
      if (cancelled) cancel();
      else end();
    } else if (previous === "waiting" && !cancelled && !locked()) press();
  }

  const cancelled = () => release(true);
  onCleanup(shortcut(accelerator, { pressed, released: () => release(false), cancelled }));
  onCleanup(cancelled);
}

export function followDictation() {
  for (const accelerator of COPILOT) bind(accelerator, "copilot");
  const accelerators = createMemo(() => JSON.stringify(dictationSettings()?.dictate ?? []));
  createEffect(() => {
    for (const accelerator of JSON.parse(accelerators()) as string[]) bind(accelerator, "dictate");
  });
  createEffect(() => {
    if (locked()) untrack(cancel);
  });
  createEffect(() => {
    const heard = speech();
    if (heard) untrack(() => heard.forEach(hear));
  });
}
