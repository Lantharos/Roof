import { TaskbarDrop } from "../../share/drop.tsx";
import { startupLayout } from "../../../../../../app/session/startup.ts";
import { trackBar } from "../../extensions/surfaces.ts";
import { createMemo, createSignal, For, outputs, type AdlerNode, type LayerPlace, type Style } from "@lantharos/adler";

import { contextMenu } from "../../../../../../app/menu/anchor.tsx";
import { alongBar, panelSide } from "../../panels/frame/placement.ts";
import { PanelPopups } from "../../panels/frame/popups.tsx";
import { alongOf, edgeOf, SPOTS, type Edge, type Island, layIslands, type IslandBox } from "../frame/model.ts";
import type { AutoHide } from "../hiding/autohide.ts";
import { arrival, type Fade } from "./fade.ts";
import { dockSize } from "../dock/overflow.tsx";
import { Group } from "../dock/group.tsx";
import { barHalo, withInk, withSurface } from "../ink/scope.ts";
import { layerFocus } from "../keyboard/focus.ts";
import type { TaskbarLayout } from "../frame/layout.ts";
import { surfaceOf } from "./look.ts";
import { taskbarMenu } from "../menu.ts";
import { above, away, HEADROOM, onEdge, vertical } from "../frame/place.ts";
import { scrollWorkspaces } from "../frame/scroll.ts";

const SLIDE_MS = 200;

function placed(output: number, box: IslandBox, margin: number): LayerPlace {
  const grown = { ...box };
  if (vertical(box.edge)) grown.width += margin + HEADROOM;
  else grown.height += margin + HEADROOM;
  if (box.edge === "bottom") grown.y -= HEADROOM;
  if (box.edge === "right") grown.x -= HEADROOM;
  if (box.edge === "top") grown.y -= margin;
  if (box.edge === "left") grown.x -= margin;
  return {
    output,
    anchor: ["top", "left"],
    width: Math.max(1, grown.width),
    height: Math.max(1, grown.height),
    exclusiveZone: -1,
    margin: [grown.y, 0, 0, grown.x],
  };
}

function IslandLayer(props: { dock: ReturnType<typeof dockSize>; output: number; index: number; island: Island; box: () => IslandBox | undefined; current: TaskbarLayout; hide: AutoHide; fade: Fade; measured: (length: number) => void }) {
  const { output, island, current, hide } = props;
  const edge = edgeOf(island.spot);
  const across = vertical(edge);
  const { metrics } = current;
  trackBar(output, island.spot, edge, metrics.radius, () => hide.revealed() ? props.box() : undefined);
  const padding = (metrics.thickness - metrics.button) / 2;
  const menu = contextMenu(() => taskbarMenu(output), { side: panelSide(edge) });
  const fallback: IslandBox = { spot: island.spot, edge, x: 0, y: 0, width: metrics.thickness, height: metrics.thickness };
  const focus = layerFocus((entry) => entry.output === output && entry.order[0] === props.index);
  const place = (): LayerPlace => ({ ...placed(output, props.box() ?? fallback, metrics.margin), input: !!props.box() && hide.revealed(), passive: above(edge), keyboard: focus.keyboard() });
  const room = onEdge(edge, metrics.margin).map((margin, side) => margin + above(edge)[side]!) as [number, number, number, number];
  const frame = (): Style => ({
    width: "100%",
    height: "100%",
    padding: room,
    ...away(edge, hide.revealed() ? 0 : current.clearance),
    starting: arrival(edge, current.clearance),
    settle: "smooth",
    settleDuration: SLIDE_MS,
    ...(props.box() ? props.fade.style() : { opacity: 0 }),
  });
  const surface = (): Style => ({ position: "absolute", inset: room, radius: metrics.radius, ...surfaceOf(current.settings, edge, true) });
  const touching = () => {
    const box = props.box() ?? fallback;
    const screen = outputs().find((candidate) => candidate.id === output);
    if (across) return { start: box.y <= 0, end: box.y + box.height >= (screen?.height ?? 0) };
    return { start: box.x <= 0, end: box.x + box.width >= (screen?.width ?? 0) };
  };
  const look = (): Style => ({ width: "100%", height: "100%", radius: metrics.radius, align: "center", justify: "center", ...barHalo() });
  return focus.follow(
    <layer class="w-full h-full" place={place} onBlur={focus.leave}>
      <view style={frame} onHover={hide.hover} onScroll={scrollWorkspaces}>
        {withSurface(() => <view style={surface} />)}
        {withInk(() => (
          <view style={look} onMenu={menu.show}>
            <TaskbarDrop radius={metrics.radius} />
            <view
              style={{ position: "absolute", inset: across ? [padding, 0, null, 0] : [0, null, 0, padding], align: "center", justify: "center" }}
              onLayout={(width, height) => {
                startupLayout(width, height);
                props.measured(across ? height : width);
              }}
            >
              <Group elements={island.elements} slot={{ output, edge, metrics, dock: props.dock, order: [props.index], island: true }} touch={false} />
            </view>
            {menu.view}
            <PanelPopups output={output} elements={island.elements} place={() => alongBar(edge, alongOf(island.spot), touching())} />
          </view>
        ))}
      </view>
    </layer> as AdlerNode,
  );
}

export function Islands(props: { output: number; current: TaskbarLayout; hideOn: (edge: Edge) => AutoHide; fade: Fade }) {
  const { output, current } = props;
  const [lengths, setLengths] = createSignal<Record<string, number>>({});
  const dock = dockSize(() => {
    const screen = outputs().find(item => item.id === output);
    const island = current.arrangement.find(item => item.elements.includes("dock"));
    if (!screen || !island) return 0;
    const edge = edgeOf(island.spot);
    const { thickness, button, margin } = current.metrics;
    const along = current.arrangement.filter(item => edgeOf(item.spot) === edge);
    const occupied = along.reduce((sum, item) => sum + (lengths()[item.spot] ?? 0) + thickness - button + margin, margin);
    const corners = vertical(edge) ? ["top", "bottom"].filter(side => current.arrangement.some(item => edgeOf(item.spot) === side)).length : 0;
    return (vertical(edge) ? screen.height : screen.width) - occupied - corners * (thickness + margin);
  });
  const boxes = createMemo(() => {
    const screen = outputs().find((candidate) => candidate.id === output);
    const measured = lengths();
    if (!screen || current.arrangement.some((island) => measured[island.spot] === undefined)) return [];
    const padding = current.metrics.thickness - current.metrics.button;
    const sized = current.arrangement.flatMap(({ spot }) => {
      const length = measured[spot]!;
      return length ? [{ spot, length: length + padding }] : [];
    });
    return layIslands(sized, { width: screen.width, height: screen.height, thickness: current.metrics.thickness, margin: current.metrics.margin, rightToLeft: false });
  });
  return (
    <For each={() => current.arrangement} by={(island) => island.spot}>
      {(island) => (
        <IslandLayer
          dock={dock}
          output={output}
          index={SPOTS.indexOf(island().spot)}
          island={island()}
          box={() => boxes().find((box) => box.spot === island().spot)}
          current={current}
          hide={props.hideOn(edgeOf(island().spot))}
          fade={props.fade}
          measured={(length) => setLengths({ ...lengths(), [island().spot]: length })}
        />
      )}
    </For>
  );
}
