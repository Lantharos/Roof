import { createMemo, highContrast, type Style } from "@lantharos/adler";
import { outputs, windowsOver, type Area } from "@lantharos/adler/shell";

import type { Edge } from "../frame/model.ts";
import { toneOf } from "../ink/color.ts";
import { taskbarInk } from "../ink/ink.ts";
import type { Bar } from "../frame/layout.ts";
import { OUTLINE } from "./look.ts";
import { vertical } from "../frame/place.ts";

type Span = [number, number];

const BRIGHT_TONE = 62;
const LIFT = 0.32;
const DIM = 0.25;
const MOST_SPANS = 4;
const RESTING_REACH = 21;
const SIDES: Record<Edge, Style["inset"]> = { bottom: [0, 0, null, 0], top: [null, 0, 0, 0], left: [0, 0, 0, null], right: [0, null, 0, 0] };


function reach(screen: { width: number; height: number }, edge: Edge, depth: number): Area {
  switch (edge) {
    case "bottom":
      return { x: 0, y: screen.height - depth, width: screen.width, height: depth };
    case "top":
      return { x: 0, y: 0, width: screen.width, height: depth };
    case "left":
      return { x: 0, y: 0, width: depth, height: screen.height };
    case "right":
      return { x: screen.width - depth, y: 0, width: depth, height: screen.height };
  }
}

function merged(spans: Span[]): Span[] {
  const joined = spans
    .sort(([a], [b]) => a - b)
    .reduce<Span[]>((all, [start, end]) => {
      const last = all.at(-1);
      if (last && start <= last[1]) last[1] = Math.max(last[1], end);
      else all.push([start, end]);
      return all;
    }, []);
  while (joined.length > MOST_SPANS) {
    const gaps = joined.slice(1).map(([start], index) => start - joined[index]![1]);
    const narrowest = gaps.indexOf(Math.min(...gaps));
    joined.splice(narrowest, 2, [joined[narrowest]![0], joined[narrowest + 1]![1]]);
  }
  return joined;
}

export function BarOutline(props: { output: number; bar: Bar }) {
  const { output, bar } = props;
  const { edge, ends } = bar;
  const across = vertical(edge);
  const screen = createMemo(() => outputs().find((candidate) => candidate.id === output));
  const area = createMemo(() => {
    const shown = screen();
    return shown ? reach(shown, edge, bar.metrics.thickness + RESTING_REACH) : null;
  });
  const touching = windowsOver(() => output, area);
  const length = () => {
    const shown = screen();
    return shown ? (across ? shown.height : shown.width) - ends[0] - ends[1] : 0;
  };
  const spans = createMemo(() =>
    merged(touching().map(({ x, y, width, height }): Span => {
      const [start, span] = across ? [y - ends[0], height] : [x - ends[0], width];
      return [Math.max(0, start), Math.min(length(), start + span)];
    })),
  );
  const shaded = (): Style => {
    if (highContrast()) return neutral;
    const behind = taskbarInk(edge).behind;
    return { glass: true, glassShade: 1 + (behind && toneOf(behind) > BRIGHT_TONE ? -DIM : LIFT) };
  };
  const neutral: Style = { background: OUTLINE };
  const piece = (start: number, end: number, look: Style): Style => ({
    position: "absolute",
    ...(across ? { inset: [start, 0, null, 0], height: end - start, width: 1 } : { inset: [0, null, 0, start], width: end - start, height: 1 }),
    ...look,
  });
  const line: Style = { position: "absolute", inset: SIDES[edge], ...(across ? { width: 1 } : { height: 1 }) };
  return (
    <view style={line}>
      {() => {
        const pieces: Style[] = [];
        let at = 0;
        for (const [start, end] of spans()) {
          if (start > at) pieces.push(piece(at, start, shaded()));
          pieces.push(piece(start, end, neutral));
          at = end;
        }
        if (at < length()) pieces.push(piece(at, length(), shaded()));
        return pieces.map((style) => <view style={style} />);
      }}
    </view>
  );
}
