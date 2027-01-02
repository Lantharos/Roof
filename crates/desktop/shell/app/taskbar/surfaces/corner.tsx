import { BoardDock } from "./board.tsx";
import { boardShown } from "../../windows/board.ts";
import { startupLayout } from "../../../../../../app/session/startup.ts";
import { createSignal, tw, withScheme, type Child, type Style } from "@lantharos/adler";
import { outputs } from "@lantharos/adler/shell";

import { type Fade } from "./fade.ts";
import { center, quick } from "../../panels/frame/status.ts";
import { StartButton } from "../dock/dock.tsx";
import { Banners } from "../../banners/banners.tsx";
import { opened, type Panel } from "../../panels/frame/panel.ts";
import { alongBar, centredOnScreen } from "../../panels/frame/placement.ts";
import { PANEL_ELEMENTS, PanelPopups } from "../../panels/frame/popups.tsx";
import { panelOutput, usePanelsOn } from "../frame/anchors.ts";
import type { Edge } from "../frame/model.ts";
import { Anchored } from "../elements.tsx";
import type { Metrics } from "../frame/layout.ts";
import { vertical } from "../frame/place.ts";
import { TimeText } from "../widgets/clock.tsx";
import { StatusIcons } from "../widgets/status.tsx";
import { scrollWorkspaces } from "../frame/scroll.ts";

export interface CornerLayout {
  startButton: boolean;
  edge: Edge;
  metrics: Metrics;
}

const MARGIN = 12;
const PILL = 36;

const pill = tw("h-9 px-3.5 flex items-center rounded-full glass bg-glass hover:bg-fill-12 active:bg-fill-18");
const pillOpen = tw("h-9 px-3.5 flex items-center rounded-full glass bg-fill-18");
const boardStatus = tw("h-9 px-3 gap-3 items-center rounded-full hover:bg-fill-12 active:bg-fill-18");
const boardStatusOpen = tw("h-9 px-3 gap-3 items-center rounded-full bg-fill-18");
const round = tw("rounded-full glass bg-glass");

const CORNERS: Record<Edge, Edge[]> = { bottom: ["bottom", "right"], top: ["top", "right"], left: ["left", "bottom"], right: ["right", "bottom"] };

function Pill(props: { panel: Panel; output: number; children: Child }) {
  return (
    <view
      style={() => {
        if (boardShown()) return opened(props.panel) ? boardStatusOpen : boardStatus;
        return opened(props.panel) ? pillOpen : pill;
      }}
      popupTarget={props.panel === quick ? "status" : "clock"}
      onClick={() => {
        usePanelsOn(props.output);
        props.panel.toggle();
      }}
    >
      {props.children}
    </view>
  );
}

export function StatusCorner(props: { output: number; current: CornerLayout; fade: Fade }) {
  const { output, current } = props;
  const { edge, metrics } = current;
  const across = vertical(edge);
  const [size, setSize] = createSignal<[number, number]>([1, 1]);
  const slot = { output, edge, metrics: { ...metrics, button: PILL, buttonRadius: PILL / 2 }, order: [] as number[] };
  const place = () => ({
    output,
    anchor: CORNERS[edge],
    width: size()[0],
    height: size()[1],
    exclusiveZone: -1,
    margin: [MARGIN, MARGIN, MARGIN, MARGIN] as [number, number, number, number],
  });
  const panelPlace = (element: string) => {
    const width = outputs().find((screen) => screen.id === output)?.width ?? 0;
    const middle = width - MARGIN - size()[0] / 2;
    return element === "gust" ? centredOnScreen(edge, middle, width) : alongBar(edge, "end", { start: false, end: false });
  };
  const row = (): Style => ({ position: "absolute", inset: [0, null, null, 0], direction: across ? "column" : "row", align: across ? (edge === "left" ? "start" : "end") : "stretch", gap: 8, ...props.fade.style() });
  return (
    <layer class="w-full h-full" place={place}>
      <view
        style={row}
        onLayout={(width, height) => {
          startupLayout(width, height);
          setSize([width, height]);
        }}
        onScroll={scrollWorkspaces}
      >
        {() => boardShown() ? (
          <view class="p-1 gap-1 items-center rounded-full glass bg-glass-deep">
            <StartButton slot={slot} />
            <BoardDock />
            <view class="w-px h-4 bg-fill-18" />
            <Pill panel={quick} output={output}>
              <StatusIcons vertical={false} gap={10} size={16} battery />
              <TimeText size={13} />
            </Pill>
          </view>
        ) : (
          <view style={{ direction: across ? "column" : "row", gap: 8, align: across ? (edge === "left" ? "start" : "end") : "center" }}>
            {current.startButton && <Anchored slot={slot} element="gust">
              <view style={round}>
                <StartButton slot={slot} />
              </view>
            </Anchored>}
            <Anchored slot={slot} element="status">
              <Pill panel={quick} output={output}>
                <StatusIcons vertical={false} gap={10} size={16} battery />
              </Pill>
            </Anchored>
            <Anchored slot={slot} element="clock">
              <Pill panel={center} output={output}>
                <TimeText size={13} />
              </Pill>
            </Anchored>
          </view>
        )}
        {() => panelOutput() === output && withScheme(null, () => <Banners />)}
        {!across && <PanelPopups output={output} elements={PANEL_ELEMENTS} place={panelPlace} />}
      </view>
    </layer>
  );
}
