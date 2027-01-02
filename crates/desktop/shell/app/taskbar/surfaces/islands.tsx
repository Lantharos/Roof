import { TaskbarDrop } from "../../share/drop.tsx";
import { startupLayout } from "../../../../../../app/session/startup.ts";
import { trackBar } from "../../extensions/surfaces.ts";
import { createMemo, For, type AdlerNode, type Style } from "@lantharos/adler";
import { outputs, type LayerPlace } from "@lantharos/adler/shell";

import { contextMenu } from "../../../../../../app/menu/anchor.tsx";
import { alongBar, panelSide } from "../../panels/frame/placement.ts";
import { PanelPopups } from "../../panels/frame/popups.tsx";
import { alongOf, idOf, SPOTS, type Island, type IslandBox } from "../frame/model.ts";
import type { AutoHide } from "../hiding/autohide.ts";
import { slide, type Fade } from "./fade.ts";
import { dockSize } from "../dock/overflow.tsx";
import { Group } from "../dock/group.tsx";
import { barHalo, withInk, withSurface } from "../ink/scope.ts";
import { layerFocus } from "../keyboard/focus.ts";
import type { Bar } from "../frame/layout.ts";
import type { Laying } from "./laying.ts";
import { surfaceOf } from "./look.ts";
import { taskbarMenu } from "../menu.ts";
import { above, HEADROOM, onEdge, vertical } from "../frame/place.ts";
import { allHidden } from "../frame/presence.ts";
import { scrollWorkspaces } from "../frame/scroll.ts";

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

function IslandLayer(props: { dock: ReturnType<typeof dockSize>; output: number; index: number; island: Island; box: () => IslandBox | undefined; bar: Bar; hide: AutoHide; fade: Fade; measured: (length: number) => void }) {
  const { output, island, bar, hide } = props;
  const id = idOf(island);
  const order = [SPOTS.indexOf(island.spot), props.index];
  const { edge, vertical: across, metrics, clearance } = bar;
  trackBar(output, id, edge, metrics.radius, () => hide.revealed() ? props.box() : undefined);
  const padding = (metrics.thickness - metrics.button) / 2;
  const menu = contextMenu(() => taskbarMenu(output), { side: panelSide(edge) });
  const fallback: IslandBox = { id, spot: island.spot, edge, x: 0, y: 0, width: metrics.thickness, height: metrics.thickness };
  const focus = layerFocus((entry) => entry.output === output && order.every((at, depth) => entry.order[depth] === at));
  const shown = () => !!props.box() && !allHidden(island.elements);
  let last = fallback;
  const settled = createMemo(() => (last = props.box() ?? last));
  const place = (): LayerPlace => ({ ...placed(output, settled(), metrics.margin), input: shown() && hide.revealed(), passive: above(edge), keyboard: focus.keyboard() });
  const room = onEdge(edge, metrics.margin).map((margin, side) => margin + above(edge)[side]!) as [number, number, number, number];
  const frame = (): Style => ({
    ...slide(edge, clearance, hide),
    padding: room,
    ...(shown() ? props.fade.style() : { opacity: 0 }),
  });
  const surface = (): Style => ({ position: "absolute", inset: room, radius: metrics.radius, ...surfaceOf(bar, true) });
  const touching = () => {
    const box = settled();
    const screen = outputs().find((candidate) => candidate.id === output);
    if (across) return { start: box.y <= 0, end: box.y + box.height >= (screen?.height ?? 0) };
    return { start: box.x <= 0, end: box.x + box.width >= (screen?.width ?? 0) };
  };
  const look = (): Style => ({ width: "100%", height: "100%", radius: metrics.radius, align: "center", justify: "center", ...barHalo(edge) });
  return focus.follow(
    <layer class="w-full h-full" place={place} onBlur={focus.leave}>
      <view style={frame} onHover={hide.hover} onScroll={scrollWorkspaces}>
        {withSurface(edge, () => <view style={surface} />)}
        {withInk(edge, () => (
          <view style={look} onMenu={menu.show}>
            <TaskbarDrop radius={metrics.radius} />
            <view
              style={{ position: "absolute", inset: across ? [padding, 0, null, 0] : [0, null, 0, padding], align: "center", justify: "center" }}
              onLayout={(width, height) => {
                startupLayout(width, height);
                props.measured(across ? height : width);
              }}
            >
              <Group elements={island.elements} slot={{ output, edge, metrics, dock: props.dock, order, island: true }} touch={false} />
            </view>
            {menu.view}
            <PanelPopups output={output} elements={island.elements} place={() => alongBar(edge, alongOf(island.spot), touching())} />
          </view>
        ))}
      </view>
    </layer> as AdlerNode,
  );
}

export function Islands(props: { output: number; bar: Bar; laying: Laying; hide: AutoHide; fade: Fade }) {
  const { output, bar, laying } = props;
  const dock = dockSize(() => laying.room(bar));
  return (
    <For each={() => bar.islands} by={idOf}>
      {(item) => {
        const island = item();
        const id = idOf(island);
        return (
          <IslandLayer
            dock={dock}
            output={output}
            index={bar.islands.indexOf(island)}
            island={island}
            box={() => laying.boxes().find((box) => box.id === id)}
            bar={bar}
            hide={props.hide}
            fade={props.fade}
            measured={(length) => laying.measured(id, length)}
          />
        );
      }}
    </For>
  );
}
