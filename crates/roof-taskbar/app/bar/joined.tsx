import { createMemo, createSignal, type Style } from "@lantharos/adler";

import { palette } from "../../../../app/palette.ts";
import { MenuAnchor, type MenuAt } from "../quick/anchor.tsx";
import { ALONGS, joinedGroups, type Along } from "./arrangement/model.ts";
import { placeAlong } from "./arrangement/geometry.ts";
import type { AutoHide } from "./autohide.ts";
import { Group } from "./group.tsx";
import type { TaskbarLayout } from "./layout.ts";
import { surfaceOf } from "./look.ts";
import { taskbarMenu } from "./menu.ts";
import { clickPeek, hoverPeek } from "./peek.ts";
import { alongEdge, away, onEdge, vertical } from "./place.ts";

const PEEK = 8;
const SLIDE_MS = 200;

function slid(current: TaskbarLayout, hide: AutoHide): Style {
  return { ...away(current.edge, hide.revealed() ? 0 : current.clearance), settle: "smooth", settleDuration: SLIDE_MS };
}

export function BarContent(props: { output: number; current: TaskbarLayout; style?: () => Style }) {
  const { output, current } = props;
  const { edge, metrics } = current;
  const across = vertical(edge);
  const groups = joinedGroups(current.arrangement, edge);
  const peek = current.touch ? 0 : PEEK;
  const [length, setLength] = createSignal(0);
  const [lengths, setLengths] = createSignal<Record<Along, number>>({ start: 0, center: 0, end: 0 });
  const [menuAt, setMenuAt] = createSignal<MenuAt | null>(null);
  const present = ALONGS.filter((along) => groups[along].length > 0);
  const measure = (along: Along) => (width: number, height: number) => setLengths({ ...lengths(), [along]: across ? height : width });
  const starts = createMemo(() => {
    const placed = placeAlong(
      { start: metrics.inset, end: length() - peek - metrics.inset },
      present.map((along) => ({ along, length: lengths()[along] })),
      metrics.inset,
      length() / 2,
    );
    return Object.fromEntries(present.map((along, index) => [along, placed[index]!])) as Record<Along, number>;
  });
  const groupStyle = (along: Along) => (): Style => {
    const start = starts()[along];
    const shown = length() > 0 ? 1 : 0;
    return across ? { position: "absolute", inset: [start, 0, null, 0], direction: "column", align: "center", opacity: shown } : { position: "absolute", inset: [0, null, 0, start], align: "center", opacity: shown };
  };
  const bar = (): Style => ({ width: "100%", height: "100%", radius: metrics.radius, clip: true, ...surfaceOf(current.settings) });
  const peekStyle: Style = {
    position: "absolute",
    inset: across ? [null, 0, 0, 0] : [0, 0, 0, null],
    width: across ? "100%" : PEEK,
    height: across ? PEEK : "100%",
    hover: { background: palette.hover },
  };
  const slot = { output, edge, metrics };
  return (
    <view style={bar} onLayout={(width, height) => setLength(across ? height : width)} onMenu={(x, y) => setMenuAt({ x, y, entries: taskbarMenu })}>
      <view style={() => ({ width: "100%", height: "100%", ...props.style?.() })}>
        {present.map((along) => (
          <view style={groupStyle(along)} onLayout={measure(along)}>
            <Group elements={groups[along]} slot={slot} touch={current.touch} />
          </view>
        ))}
      </view>
      {peek > 0 && <view style={peekStyle} onHover={hoverPeek} onClick={clickPeek} />}
      {() => {
        const at = menuAt();
        return at && <MenuAnchor at={at} close={() => setMenuAt(null)} />;
      }}
    </view>
  );
}

export function JoinedBar(props: { output: number; current: TaskbarLayout; hide: AutoHide }) {
  const { output, current, hide } = props;
  const { edge, metrics } = current;
  return (
    <layer class="w-full h-full" place={() => alongEdge(output, edge, metrics.thickness, metrics.margin, { input: hide.revealed() })}>
      <view style={() => ({ width: "100%", height: "100%", padding: onEdge(edge, metrics.margin), ...slid(current, hide) })} onHover={hide.hover}>
        <BarContent output={output} current={current} />
      </view>
    </layer>
  );
}
