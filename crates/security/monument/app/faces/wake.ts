import { createSignal, screen, type Accessor, type Drag } from "@lantharos/adler";

const FLING_VELOCITY = 0.4;
const RUBBERBAND = 0.55;
const DECELERATION = 0.997;

export interface Progress {
  value: number;
  following: boolean;
}

export interface Wake {
  progress: Accessor<Progress>;
  awake: Accessor<boolean>;
  wake(): void;
  sleep(): void;
  drag: Drag;
}

export interface WakeHandlers {
  woken: () => void;
  asleep: () => void;
}

const rubberband = (overshoot: number) => Math.sign(overshoot) * (1 - 1 / (Math.abs(overshoot) * RUBBERBAND + 1));
const projection = (velocity: number) => ((velocity / 1000) * DECELERATION) / (1 - DECELERATION);
const banded = (progress: number) => (progress < 0 ? rubberband(progress) : progress > 1 ? 1 + rubberband(progress - 1) : progress);
const nearest = (progress: number) => Math.round(Math.min(1, Math.max(0, progress)));

export function createWake({ woken, asleep }: WakeHandlers): Wake {
  const [progress, setProgress] = createSignal<Progress>({ value: 0, following: false });
  const [awake, setAwake] = createSignal(false);
  let start = 0;
  let tracked = 0;

  const settle = (woke: boolean) => {
    setAwake(woke);
    setProgress({ value: woke ? 1 : 0, following: false });
    if (woke) woken();
    else asleep();
  };
  const distance = () => screen().height / 2;

  return {
    progress,
    awake,
    wake: () => (awake() ? woken() : settle(true)),
    sleep: () => awake() && settle(false),
    drag: {
      start() {
        woken();
        start = tracked = progress().value;
      },
      move(_dx, dy) {
        tracked = start - dy / distance();
        setProgress({ value: banded(tracked), following: true });
      },
      end(_velocityX, velocityY) {
        const velocity = -velocityY / distance();
        let end = nearest(tracked + projection(velocity));
        if (end === nearest(start) && Math.abs(velocity) >= FLING_VELOCITY) end = nearest(end + Math.sign(velocity));
        settle(end === 1);
      },
    },
  };
}
