import { batch, motion, onCleanup, type Drag } from "@lantharos/adler";

import type { Slot } from "../../taskbar/dock/dock.tsx";
import { usePanelsOn } from "../../taskbar/frame/anchors.ts";
import { opened, type Panel } from "./panel.ts";

const START = 10;
const TRAVEL = 292;
const THROW = 0.11;

export function pullPanel(slot: Slot, panel: Panel, prepare?: () => boolean): Drag | undefined {
  if (!slot.island) return;
  const vertical = slot.edge === "top" || slot.edge === "bottom";
  const direction = slot.edge === "bottom" || slot.edge === "right" ? -1 : 1;
  const distance = (x: number, y: number) => direction * (vertical ? y : x);
  let state: "idle" | "waiting" | "pulling" = "idle";

  const cancel = () => {
    if (state === "pulling" && typeof panel.fluid() === "number") panel.close();
    state = "idle";
  };
  onCleanup(cancel);

  return {
    cancel,
    start() {
      cancel();
      if (!opened(panel) && motion() === "full") state = "waiting";
    },
    move(dx, dy) {
      if (state === "idle") return;
      const along = distance(dx, dy);
      if (state === "waiting") {
        if (Math.hypot(dx, dy) < START) return;
        if (along <= Math.abs(vertical ? dx : dy) || opened(panel) || (prepare && !prepare())) return cancel();
        state = "pulling";
        usePanelsOn(slot.output);
      } else if (typeof panel.fluid() !== "number") return cancel();
      panel.pull(Math.min(1, Math.max(0, along / TRAVEL)));
    },
    end(vx, vy) {
      if (state === "pulling") {
        const progress = panel.fluid();
        if (typeof progress === "number") {
          const commit = progress > 0 && progress + distance(vx, vy) * THROW / TRAVEL >= 0.5;
          batch(() => commit ? panel.release() : panel.close());
        }
      }
      state = "idle";
    },
  };
}
