import { TaskbarDrop } from "../../share/drop.tsx";
import { startupLayout } from "../../../../../../app/session/startup.ts";
import { trackBar } from "../../extensions/surfaces.ts";
import { outputs, createMemo, createSignal, type Accessor, type AdlerNode, type LayerPlace, type Style } from "@lantharos/adler";

import { palette } from "../../../../../../app/look/palette.ts";
import { contextMenu } from "../../../../../../app/menu/anchor.tsx";
import { alongBar, panelSide } from "../../panels/frame/placement.ts";
import { PanelPopups } from "../../panels/frame/popups.tsx";
import { ALONGS, joinedGroups, type Along, type Edge, placeAlong } from "../frame/model.ts";
import type { AutoHide } from "../hiding/autohide.ts";
import { arrival, type Fade } from "./fade.ts";
import { dockSize } from "../dock/overflow.tsx";
import { Group } from "../dock/group.tsx";
import { barHalo, withInk, withSurface } from "../ink/scope.ts";
import { layerFocus } from "../keyboard/focus.ts";
import { extendsOverWallpaper, type TaskbarLayout } from "../frame/layout.ts";
import { surfaceOf } from "./look.ts";
import { taskbarMenu } from "../menu.ts";
import { BarOutline } from "./outline.tsx";
import { clickPeek, hoverPeek } from "../hiding/peek.ts";
import { above, alongEdge, away, HEADROOM, vertical } from "../frame/place.ts";
import { createTablet, TabletContent } from "../tablet/tablet.tsx";
import { scrollWorkspaces } from "../frame/scroll.ts";

const PEEK = 8;
const SLIDE_MS = 200;
const FRAME_KEY = "taskbar-frame";

function frameInset(edge: Edge, margin: number): Style["inset"] {
  switch (edge) {
    case "bottom":
      return [null, margin, margin, margin];
    case "top":
      return [margin, margin, null, margin];
    case "left":
      return [margin, null, margin, margin];
    case "right":
      return [margin, margin, margin, null];
  }
}

function frameBox(current: TaskbarLayout): Style {
  const { edge, metrics } = current;
  return { position: "absolute", inset: frameInset(edge, metrics.margin), ...(vertical(edge) ? { width: metrics.thickness } : { height: metrics.thickness }) };
}

export function BarContent(props: { output: number; current: TaskbarLayout; style?: () => Style }) {
  const { output, current } = props;
  const { edge, metrics } = current;
  const across = vertical(edge);
  const groups = joinedGroups(current.arrangement, edge);
  const peek = current.touch ? 0 : PEEK;
  const [length, setLength] = createSignal(0);
  const [lengths, setLengths] = createSignal<Record<Along, number>>({ start: 0, center: 0, end: 0 });
  const menu = contextMenu(() => taskbarMenu(output), { side: panelSide(edge) });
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
  const peekStyle: Style = {
    position: "absolute",
    inset: across ? [null, 0, 0, 0] : [0, 0, 0, null],
    width: across ? "100%" : PEEK,
    height: across ? PEEK : "100%",
    hover: { background: palette.hover },
  };
  const dock = dockSize(() => length() - peek - (present.length + 1) * metrics.inset
    - present.reduce((total, along) => total + lengths()[along], 0));
  const slot = { dock, output, edge, metrics, order: [] as number[] };
  const touching = { start: metrics.margin === 0, end: metrics.margin === 0 };
  const panels = (along: Along) => !across && <PanelPopups output={output} elements={groups[along]} place={() => alongBar(edge, along, touching)} />;
  return (
    <view
      style={() => ({ width: "100%", height: "100%", radius: metrics.radius, clip: current.touch, ...barHalo() })}
      onLayout={(width, height) => {
        startupLayout(width, height);
        setLength(across ? height : width);
      }}
      onMenu={menu.show}
    >
      <TaskbarDrop radius={metrics.radius} />
      {peek > 0 && (
        <view style={{ position: "absolute", inset: [0, 0, 0, 0], radius: metrics.radius, clip: true }}>
          <view style={peekStyle} onHover={hoverPeek} onClick={clickPeek} />
        </view>
      )}
      <view style={() => ({ width: "100%", height: "100%", ...props.style?.() })}>
        {present.map((along) => (
          <view style={groupStyle(along)} onLayout={measure(along)}>
            <Group elements={groups[along]} slot={{ ...slot, order: [ALONGS.indexOf(along)] }} touch={current.touch} />
            {along === "center" && panels("center")}
          </view>
        ))}
      </view>
      {panels("start")}
      {panels("end")}
      {menu.view}
    </view>
  );
}

export function Frame(props: { current: TaskbarLayout; style: () => Style }) {
  const outlined = props.current.style !== "bar";
  return withSurface(() => (
    <view style={() => ({ ...props.style(), layoutId: FRAME_KEY, morph: "bottom", settle: "smooth", ...surfaceOf(props.current.settings, props.current.edge, outlined) })} />
  ));
}

function WallpaperBlur(props: { output: number; current: TaskbarLayout; hide: AutoHide }) {
  const { output, current, hide } = props;
  const depth = Math.round(current.metrics.thickness * 1.5);
  const place = () => alongEdge(output, current.edge, depth, 0, { level: "bottom", input: false });
  return (
    <layer class="w-full h-full" place={place}>
      <view style={() => ({ ...slide(current.edge, depth, hide), glass: true, glassFade: current.edge })} />
    </layer>
  );
}

function slide(edge: Edge, distance: number, hide: AutoHide): Style {
  return {
    width: "100%",
    height: "100%",
    ...away(edge, hide.revealed() ? 0 : distance),
    starting: arrival(edge, distance),
    settle: "smooth",
    settleDuration: SLIDE_MS,
  };
}

function Bar(props: { output: number; current: TaskbarLayout; hide: AutoHide }) {
  const { output, current, hide } = props;
  const box = frameBox(current);
  const { margin, thickness, radius } = current.metrics;
  trackBar(output, "joined", current.edge, radius, () => {
    const screen = outputs().find(item => item.id === output);
    if (!screen || !hide.revealed()) return;
    return {
      x: current.edge === "right" ? screen.width - margin - thickness : margin,
      y: current.edge === "bottom" ? screen.height - margin - thickness : margin,
      width: current.vertical ? thickness : screen.width - 2 * margin,
      height: current.vertical ? screen.height - 2 * margin : thickness,
    };
  });
  const blurred = current.settings.look === "glass" || current.settings.look === "accent";
  const extended = () => extendsOverWallpaper(current) && !hide.overlapping();
  return (
    <view style={() => slide(current.edge, current.clearance, hide)}>
      {() => extended()
        ? <WallpaperBlur output={output} current={current} hide={hide} />
        : <Frame current={current} style={() => ({ ...box, radius: current.metrics.radius })} />}
      {withInk(() => (
        <view style={box}>
          <BarContent output={output} current={current} />
        </view>
      ))}
      {current.style === "bar" && blurred && (
        <view style={box}>
          <BarOutline output={output} current={current} />
        </view>
      )}
    </view>
  );
}

export function JoinedSurface(props: { output: number; primary: boolean; current: Accessor<TaskbarLayout>; hide: AutoHide; fade: Fade }) {
  const { output, hide } = props;
  const tablet = createTablet(props.current, hide.active);
  const focus = layerFocus((entry) => entry.output === output);
  const place = (): LayerPlace => {
    const current = props.current();
    const keyboard = focus.keyboard();
    if (current.touch) return { output, anchor: ["bottom", "left", "right"], width: 0, height: tablet.height(), exclusiveZone: -1, keyboard };
    return alongEdge(output, current.edge, current.metrics.thickness + HEADROOM, current.metrics.margin, { margin: [0, 0, 0, 0], input: hide.revealed(), passive: above(current.edge), keyboard });
  };
  return focus.follow(
    <layer class="w-full h-full" place={place} onBlur={focus.leave}>
      <view style={() => ({ width: "100%", height: "100%", ...props.fade.style() })} onHover={hide.hover} onScroll={scrollWorkspaces}>
        {() => {
          const current = props.current();
          return current.touch ? (
            <TabletContent output={output} primary={props.primary} current={current} tablet={tablet} />
          ) : (
            <Bar output={output} current={current} hide={hide} />
          );
        }}
      </view>
    </layer> as AdlerNode,
  );
}
