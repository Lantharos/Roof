import { TaskbarDrop } from "../../share/drop.tsx";
import { startupLayout } from "../../../../../../app/session/startup.ts";
import { trackBar } from "../../extensions/surfaces.ts";
import { outputs, createMemo, createSignal, untrack, type Accessor, type AdlerNode, type LayerPlace, type Style } from "@lantharos/adler";

import { palette } from "../../../../../../app/look/palette.ts";
import { contextMenu } from "../../../../../../app/menu/anchor.tsx";
import { alongBar, panelSide } from "../../panels/frame/placement.ts";
import { PanelPopups } from "../../panels/frame/popups.tsx";
import { ALONGS, boxOf, islandAt, placeAlong, spotAt, SPOTS, type Along, type Edge } from "../frame/model.ts";
import type { AutoHide } from "../hiding/autohide.ts";
import { arrival, type Fade } from "./fade.ts";
import { dockSize } from "../dock/overflow.tsx";
import { Group } from "../dock/group.tsx";
import { barHalo, withInk, withSurface } from "../ink/scope.ts";
import { layerFocus } from "../keyboard/focus.ts";
import { extendsOverWallpaper, frameOf, type Bar } from "../frame/layout.ts";
import { surfaceOf } from "./look.ts";
import { taskbarMenu } from "../menu.ts";
import { BarOutline } from "./outline.tsx";
import { clickPeek, hoverPeek } from "../hiding/peek.ts";
import { above, alongEdge, away, HEADROOM, within } from "../frame/place.ts";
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

function frameBox({ edge, vertical, metrics }: Bar): Style {
  return { position: "absolute", inset: frameInset(edge, metrics.margin), ...(vertical ? { width: metrics.thickness } : { height: metrics.thickness }) };
}

export function BarContent(props: { output: number; bar: Bar; style?: () => Style }) {
  const { output, bar } = props;
  const { edge, vertical: across, metrics } = bar;
  const groups = Object.fromEntries(ALONGS.map((along) => [along, islandAt(bar.islands, spotAt(edge, along))?.elements ?? []])) as Record<Along, string[]>;
  const peek = bar.apps && !bar.touch ? PEEK : 0;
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
      style={() => ({ width: "100%", height: "100%", radius: metrics.radius, clip: bar.touch, ...barHalo(edge) })}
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
            <Group elements={groups[along]} slot={{ ...slot, order: [SPOTS.indexOf(spotAt(edge, along))] }} touch={bar.touch} />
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

export function Frame(props: { output: number; bar: Bar; style: () => Style }) {
  const { output, bar } = props;
  return withSurface(bar.edge, () => (
    <view style={() => ({ ...props.style(), layoutId: `${FRAME_KEY}-${output}-${bar.edge}`, morph: "bottom", settle: "smooth", ...surfaceOf(bar, bar.shape !== "bar") })} />
  ));
}

function WallpaperBlur(props: { output: number; bar: Bar; hide: AutoHide }) {
  const { output, bar: { edge, ends, metrics }, hide } = props;
  const depth = Math.round(metrics.thickness * 1.5);
  const place = () => alongEdge(output, edge, depth, 0, { level: "bottom", input: false, margin: within(edge, ends) });
  return (
    <layer class="w-full h-full" place={place}>
      <view style={() => ({ ...slide(edge, depth, hide), glass: true, glassFade: edge })} />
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

function RegularBar(props: { output: number; bar: Bar; hide: AutoHide }) {
  const { output, bar, hide } = props;
  const { edge, ends, look, metrics } = bar;
  const box = frameBox(bar);
  trackBar(output, `joined-${edge}`, edge, metrics.radius, () => {
    const screen = outputs().find(item => item.id === output);
    if (!screen || !hide.revealed()) return;
    const length = bar.vertical ? screen.height : screen.width;
    return boxOf(frameOf(bar), { start: ends[0] + metrics.margin, end: length - ends[1] - metrics.margin }, screen);
  });
  const blurred = look === "glass" || look === "accent";
  const extended = () => extendsOverWallpaper(bar) && !hide.overlapping();
  return (
    <view style={() => slide(edge, bar.clearance, hide)}>
      {() => extended()
        ? <WallpaperBlur output={output} bar={bar} hide={hide} />
        : <Frame output={output} bar={bar} style={() => ({ ...box, radius: metrics.radius })} />}
      {withInk(edge, () => (
        <view style={box}>
          <BarContent output={output} bar={bar} />
        </view>
      ))}
      {bar.shape === "bar" && blurred && (
        <view style={box}>
          <BarOutline output={output} bar={bar} />
        </view>
      )}
    </view>
  );
}

export function JoinedSurface(props: { output: number; primary: boolean; current: Accessor<Bar>; hide: AutoHide; fade: Fade }) {
  const { output, hide } = props;
  const tablet = createTablet(props.current, hide.active);
  const { edge } = untrack(props.current);
  const focus = layerFocus((entry) => entry.output === output && entry.edge === edge);
  const place = (): LayerPlace => {
    const { touch, metrics, ends } = props.current();
    const keyboard = focus.keyboard();
    if (touch) return { output, anchor: ["bottom", "left", "right"], width: 0, height: tablet.height(), exclusiveZone: -1, keyboard };
    return alongEdge(output, edge, metrics.thickness + HEADROOM, metrics.margin, { margin: within(edge, ends), input: hide.revealed(), passive: above(edge), keyboard });
  };
  return focus.follow(
    <layer class="w-full h-full" place={place} onBlur={focus.leave}>
      <view style={() => ({ width: "100%", height: "100%", ...props.fade.style() })} onHover={hide.hover} onScroll={scrollWorkspaces}>
        {() => {
          const bar = props.current();
          return bar.touch ? (
            <TabletContent output={output} primary={props.primary} bar={bar} tablet={tablet} />
          ) : (
            <RegularBar output={output} bar={bar} hide={hide} />
          );
        }}
      </view>
    </layer> as AdlerNode,
  );
}
