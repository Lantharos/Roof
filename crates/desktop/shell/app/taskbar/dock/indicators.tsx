import { after, createMemo, createSignal, feed, onCleanup, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../app/accent.ts";
import { palette } from "../../../../../../app/palette.ts";
import { bare } from "./groups.ts";
import type { Edge } from "../frame/model.ts";
import { vertical } from "../frame/place.ts";

const PROGRESS_LENGTH = 28;
const PROGRESS_INSET = 5;
const PROGRESS_THICKNESS = 3;
const FLASHES = 3;
const FLASH_MS = 400;
const SETTLE_MS = 300;
const SETTLED = 190 / 255;

export interface LauncherEntry {
  count: number;
  countVisible: boolean;
  progress: number;
  progressVisible: boolean;
  urgent: boolean;
}

const launchers = feed<Record<string, LauncherEntry>>("launchers");
const byKey = createMemo(() => new Map(Object.entries(launchers() ?? {}).map(([app, entry]) => [bare(app), entry])));

export const launcherEntry = (key: string) => byKey().get(key);

const attending = new Set<string>();

export function startsAttention(key: string, urgent: boolean): boolean {
  if (!urgent) {
    attending.delete(key);
    return false;
  }
  if (attending.has(key)) return false;
  attending.add(key);
  return true;
}

const outward = (edge: Edge) => (edge === "bottom" || edge === "right" ? 1 : -1);

export function Badge(props: { count: number }) {
  const style: Style = {
    position: "absolute",
    inset: [1, 1, null, null],
    minWidth: 16,
    height: 16,
    padding: [0, 4, 0, 4],
    radius: 999,
    background: palette.danger,
    color: "#ffffff",
    fontSize: 10,
    fontWeight: 700,
    tabular: true,
    align: "center",
    justify: "center",
  };
  return <view style={style}>{props.count > 99 ? "99+" : `${props.count}`}</view>;
}

export function Progress(props: { fraction: number; size: number; edge: Edge }) {
  const along = (props.size - PROGRESS_LENGTH) / 2;
  const across = outward(props.edge) > 0 ? props.size - PROGRESS_INSET : PROGRESS_INSET - PROGRESS_THICKNESS;
  const fill = Math.round(PROGRESS_LENGTH * Math.min(1, Math.max(0, props.fraction)));
  const upright = vertical(props.edge);
  const track: Style = {
    position: "absolute",
    inset: upright ? [along, null, null, across] : [across, null, null, along],
    width: upright ? PROGRESS_THICKNESS : PROGRESS_LENGTH,
    height: upright ? PROGRESS_LENGTH : PROGRESS_THICKNESS,
    radius: 999,
    background: palette["fill-18"],
    clip: true,
  };
  const filled: Style = {
    width: upright ? PROGRESS_THICKNESS : fill,
    height: upright ? fill : PROGRESS_THICKNESS,
    radius: 999,
    background: accent.primary,
    settle: "smooth",
    settleDuration: 200,
  };
  return (
    <view style={track}>
      <view style={filled} />
    </view>
  );
}

export function Attention(props: { flash: boolean; radius: number }) {
  const [shown, setShown] = createSignal(props.flash ? 0 : SETTLED);
  let stop = () => {};
  if (props.flash) {
    const step = (left: number) => {
      if (left === 0) return setShown(SETTLED);
      setShown(left % 2 === 0 ? 1 : 0);
      stop = after(FLASH_MS, () => step(left - 1));
    };
    stop = after(0, () => step(FLASHES * 2));
  }
  onCleanup(() => stop());
  const style = (): Style => ({
    position: "absolute",
    inset: [0, 0, 0, 0],
    radius: props.radius,
    background: palette.attention,
    opacity: shown(),
    settle: "smooth",
    settleDuration: shown() === SETTLED ? SETTLE_MS : FLASH_MS,
  });
  return <view style={style} />;
}
