import { after, createEffect, createMemo, createSignal, onCleanup, toplevels, untrack, type Accessor, type Drag } from "@lantharos/adler";

import type { TaskbarLayout } from "../frame/layout.ts";
import { STRIP_HEIGHT } from "../frame/layout.ts";

const IDLE_COLLAPSE = 5000;
const FLICK_SPEED = 300;
const RUBBERBAND = 0.55;
const SETTLE_MS = 350;

export const clampUnit = (value: number) => Math.min(1, Math.max(0, value));
const rubberband = (over: number, size: number) => (1 - 1 / ((over * RUBBERBAND) / size + 1)) * size;

export interface Tablet {
  expanded: Accessor<boolean>;
  dragging: () => boolean;
  offset(): number;
  progress(): number;
  lift(): number;
  height(): number;
  arrive(): void;
  expand(): void;
  drag: Drag;
}

export function createTablet(current: Accessor<TaskbarLayout>, panelShown: Accessor<boolean>): Tablet {
  const thickness = () => current().metrics.thickness;
  const travel = () => thickness() - STRIP_HEIGHT;
  const [expanded, setExpanded] = createSignal(false);
  const [pulled, setPulled] = createSignal<number | null>(null);
  const [open, setOpen] = createSignal(false);
  let stopIdle = () => {};
  let stopSettling = () => {};

  const offset = () => {
    const distance = pulled();
    if (distance === null) return expanded() ? 0 : travel();
    return travel() - Math.min(distance, travel()) - rubberband(Math.max(0, distance - travel()), travel());
  };
  const progress = () => {
    const distance = pulled();
    return distance === null ? (expanded() ? 1 : 0) : clampUnit(distance / travel());
  };
  const lift = () => Math.max(0, -offset());
  const hold = () => {
    stopSettling();
    setOpen(true);
    stopSettling = after(SETTLE_MS, () => setOpen(false));
  };

  const settle = (expand: boolean) => {
    stopIdle();
    setPulled(null);
    setExpanded(expand);
    if (expand) {
      stopSettling();
      setOpen(true);
    } else hold();
  };

  const active = createMemo(() => current().touch && panelShown());
  let wasOpen = false;
  createEffect(() => {
    if (!expanded()) {
      wasOpen = false;
      return;
    }
    const shown = active();
    if (shown) stopIdle();
    else if (wasOpen) settle(false);
    else stopIdle = after(IDLE_COLLAPSE, () => settle(false));
    wasOpen = shown;
  });
  onCleanup(() => {
    stopIdle();
    stopSettling();
  });

  const focused = createMemo(() => toplevels().find((window) => window.activated)?.id);
  createEffect(() => {
    focused();
    if (untrack(expanded) && !untrack(active)) settle(false);
  });

  return {
    expanded,
    dragging: () => pulled() !== null,
    offset,
    progress,
    lift,
    height: () => (open() || expanded() || pulled() !== null ? thickness() + lift() : STRIP_HEIGHT),
    arrive: hold,
    expand: () => settle(true),
    drag: {
      start: () => {
        stopSettling();
        setOpen(true);
        setPulled(0);
      },
      move: (_dx: number, dy: number) => setPulled(-dy),
      end: (_vx: number, vy: number) => {
        const distance = pulled() ?? 0;
        const speed = -vy;
        settle(speed > FLICK_SPEED || (speed > -FLICK_SPEED && distance > travel() / 2));
      },
    },
  };
}
