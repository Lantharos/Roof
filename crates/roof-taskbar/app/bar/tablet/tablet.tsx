import { after, createEffect, createMemo, createSignal, toplevels, untrack, type Style } from "@lantharos/adler";

import { palette } from "../../../../../app/palette.ts";
import { BarContent } from "../joined.tsx";
import type { TaskbarLayout } from "../layout.ts";
import { STRIP_HEIGHT } from "../layout.ts";
import { TimeText } from "../widgets/clock.tsx";
import { StatusIcons } from "../widgets/status.tsx";

const IDLE_COLLAPSE = 5000;
const FLICK_SPEED = 300;
const LAYER_SCALE = 0.94;
const HANDLE_WIDTH = 64;
const HANDLE_STRETCH = 0.6;
const HANDLE_FADE = 0.35;
const RUBBERBAND = 0.55;
const SETTLE_MS = 300;

const clampUnit = (value: number) => Math.min(1, Math.max(0, value));
const rubberband = (over: number, size: number) => (1 - 1 / ((over * RUBBERBAND) / size + 1)) * size;

export function TabletBar(props: { output: number; primary: boolean; current: TaskbarLayout }) {
  const { output, current } = props;
  const travel = current.metrics.thickness - STRIP_HEIGHT;
  const [expanded, setExpanded] = createSignal(false);
  const [pulled, setPulled] = createSignal<number | null>(null);
  const [open, setOpen] = createSignal(false);
  let stopIdle = () => {};
  let stopSettling = () => {};

  const offset = () => {
    const distance = pulled();
    if (distance === null) return expanded() ? 0 : travel;
    return travel - Math.min(distance, travel) - rubberband(Math.max(0, distance - travel), travel);
  };
  const progress = () => {
    const distance = pulled();
    return distance === null ? (expanded() ? 1 : 0) : clampUnit(distance / travel);
  };
  const lift = () => Math.max(0, -offset());

  const settle = (expand: boolean) => {
    stopIdle();
    stopSettling();
    setPulled(null);
    setExpanded(expand);
    setOpen(true);
    if (expand) stopIdle = after(IDLE_COLLAPSE, () => settle(false));
    else stopSettling = after(SETTLE_MS, () => setOpen(false));
  };

  const focused = createMemo(() => toplevels().find((window) => window.activated)?.id);
  createEffect(() => {
    focused();
    if (untrack(expanded)) settle(false);
  });

  const drag = {
    start: () => {
      stopSettling();
      setOpen(true);
      setPulled(0);
    },
    move: (_dx: number, dy: number) => setPulled(-dy),
    end: (_vx: number, vy: number) => {
      const distance = pulled() ?? 0;
      const speed = -vy;
      settle(speed > FLICK_SPEED || (speed > -FLICK_SPEED && distance > travel / 2));
    },
  };

  const height = () => (open() ? current.metrics.thickness + lift() : STRIP_HEIGHT);
  const place = () => ({ output, anchor: ["bottom", "left", "right"] as ("bottom" | "left" | "right")[], width: 0, height: height(), exclusiveZone: -1 });
  const frame = (): Style => ({
    position: "absolute",
    inset: open() ? [null, 0, 0, 0] : [0, 0, null, 0],
    height: current.metrics.thickness + lift(),
    y: open() ? offset() : 0,
    settle: pulled() === null ? "snappy" : "follow",
  });
  const shown = () => clampUnit((progress() - 0.25) / 0.75);
  const content = (): Style => ({ opacity: shown(), scale: LAYER_SCALE + (1 - LAYER_SCALE) * shown() });
  const strip = (): Style => ({
    position: "absolute",
    inset: [0, 0, null, 0],
    height: STRIP_HEIGHT,
    padding: [0, 12, 0, 12],
    align: "center",
    justify: "end",
    opacity: clampUnit(1 - progress() * 2),
  });
  const handle = (): Style => ({
    width: HANDLE_WIDTH * (1 + progress() * HANDLE_STRETCH),
    height: 4,
    radius: 2,
    background: palette["ink-40"],
    opacity: Math.max(0, 1 - progress() / HANDLE_FADE),
    settle: pulled() === null ? "snappy" : "follow",
  });
  return (
    <layer class="w-full h-full" place={place}>
      <view style={frame}>
        <BarContent output={output} current={current} style={content} />
        {() =>
          !expanded() && (
            <view style={strip} onClick={() => settle(true)} onDrag={drag}>
              <view style={{ position: "absolute", inset: [0, 0, 0, 0], align: "center", justify: "center" }}>
                <view style={handle} />
              </view>
              <view style={{ direction: "row", align: "center", gap: 10 }}>
                <StatusIcons vertical={false} gap={10} size={14} battery={props.primary} />
                <TimeText size={12} />
              </view>
            </view>
          )
        }
      </view>
    </layer>
  );
}
