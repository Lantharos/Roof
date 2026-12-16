import { after, createSignal, type Drag } from "@lantharos/adler";

const DISMISS_SHARE = 0.4;
const FLING_SPEED = 500;
const FADE_SHARE = 0.75;
const FLY_PAST = 48;
const FADE_MS = 167;

type Settle = "follow" | "snappy" | "thrown";
type Axis = "x" | "y";

interface Offset {
  x: number;
  y: number;
  opacity: number;
  settle: Settle;
}

export interface Swipe {
  drag: Drag;
  offset: () => Offset;
  dismiss(): void;
}

const resting: Offset = { x: 0, y: 0, opacity: 1, settle: "snappy" };

function rubberband(overshoot: number, size: number): number {
  const pulled = -overshoot;
  return -(pulled * size) / (pulled + size) / 2;
}

export function whenActive(active: () => boolean, drag: () => Drag): Drag {
  return {
    start: (x, y, width, height) => active() && drag().start?.(x, y, width, height),
    move: (dx, dy) => active() && drag().move?.(dx, dy),
    end: (vx, vy) => active() && drag().end?.(vx, vy),
  };
}

export function createSwipe(dismissed: () => void, downward = false): Swipe {
  const [offset, setOffset] = createSignal(resting);
  let size = { x: 0, y: 0 };
  let axis: Axis | null = null;
  let base = 0;
  let leaving = false;

  const place = (along: Axis, shown: number, opacity: number, settle: Settle) =>
    setOffset({ x: along === "x" ? shown : 0, y: along === "y" ? shown : 0, opacity, settle });

  const flyOut = (along: Axis) => {
    leaving = true;
    place(along, size[along] + FLY_PAST, 0, "thrown");
    after(FADE_MS, dismissed);
  };

  return {
    offset,
    dismiss() {
      if (leaving) return;
      size.x ||= 380;
      flyOut("x");
    },
    drag: {
      start(_x, _y, width, height) {
        size = { x: width, y: height };
        axis = null;
      },
      move(dx, dy) {
        if (leaving) return;
        if (!axis) {
          axis = downward && Math.abs(dy) > Math.abs(dx) ? "y" : "x";
          base = Math.max(0, offset()[axis]);
        }
        const length = size[axis];
        const raw = base + (axis === "x" ? dx : dy);
        const shown = raw >= 0 ? raw : rubberband(raw, length);
        place(axis, shown, 1 - Math.min(1, Math.max(0, shown / (length * FADE_SHARE))), "follow");
      },
      end(vx, vy) {
        if (leaving || !axis) return;
        const velocity = axis === "x" ? vx : vy;
        const far = offset()[axis] > size[axis] * DISMISS_SHARE;
        if (velocity > FLING_SPEED || (far && velocity > -FLING_SPEED)) flyOut(axis);
        else setOffset(resting);
      },
    },
  };
}
