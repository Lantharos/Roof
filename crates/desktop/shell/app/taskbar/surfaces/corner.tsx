import { createSignal, tw, type Child, type Style } from "@lantharos/adler";

import { type Fade } from "./fade.ts";
import { center, NotificationCenter } from "../../panels/center.tsx";
import { StartButton } from "../dock/dock.tsx";
import { Banners } from "../../banners/banners.tsx";
import { quick, QuickSettings } from "../../panels/quick/quick.tsx";
import { Start } from "../../start/start.tsx";
import { startShown } from "../../start/state.ts";
import { opened, type Panel } from "../../panels/frame/panel.ts";
import { usePanelsOn } from "../frame/anchors.ts";
import type { Edge } from "../frame/model.ts";
import { Anchored } from "../elements.tsx";
import type { TaskbarLayout } from "../frame/layout.ts";
import { vertical } from "../frame/place.ts";
import { TimeText } from "../widgets/clock.tsx";
import { StatusIcons } from "../widgets/status.tsx";
import { scrollWorkspaces } from "../frame/scroll.ts";

const MARGIN = 12;
const PILL = 36;

const pill = tw("h-9 px-3.5 flex items-center rounded-full glass bg-glass hover:bg-fill-12 active:bg-fill-18");
const pillOpen = tw("h-9 px-3.5 flex items-center rounded-full glass bg-fill-18");
const round = tw("rounded-full glass bg-glass");

const CORNERS: Record<Edge, Edge[]> = { bottom: ["bottom", "right"], top: ["top", "right"], left: ["left", "bottom"], right: ["right", "bottom"] };

function Pill(props: { panel: Panel; output: number; children: Child }) {
  return (
    <view
      style={() => (opened(props.panel) ? pillOpen : pill)}
      onClick={() => {
        usePanelsOn(props.output);
        props.panel.toggle();
      }}
      onHover={props.panel.pointing}
    >
      {props.children}
    </view>
  );
}

export function StatusCorner(props: { output: number; current: TaskbarLayout; fade: Fade }) {
  const { output, current } = props;
  const across = vertical(current.edge);
  const [size, setSize] = createSignal<[number, number]>([1, 1]);
  const slot = { output, edge: current.edge, metrics: { ...current.metrics, button: PILL, buttonRadius: PILL / 2 }, order: [] as number[] };
  const place = () => ({
    output,
    anchor: CORNERS[current.edge],
    width: size()[0],
    height: size()[1],
    exclusiveZone: -1,
    margin: [MARGIN, MARGIN, MARGIN, MARGIN] as [number, number, number, number],
  });
  const row = (): Style => ({ position: "absolute", inset: [0, null, null, 0], direction: across ? "column" : "row", align: across ? (current.edge === "left" ? "start" : "end") : "stretch", gap: 8, ...props.fade.style() });
  return (
    <layer class="w-full h-full" place={place}>
      <view style={row} onLayout={(width, height) => setSize([width, height])} onScroll={scrollWorkspaces}>
        <Anchored slot={slot} popups={() => () => startShown() && <Start />}>
          {current.startButton && (
            <view style={round}>
              <StartButton slot={slot} />
            </view>
          )}
        </Anchored>
        <Anchored slot={slot} popups={() => () => quick.shown() && <QuickSettings />}>
          <Pill panel={quick} output={output}>
            <StatusIcons vertical={false} gap={10} size={16} battery />
          </Pill>
        </Anchored>
        <Anchored slot={slot} popups={() => [() => center.shown() && <NotificationCenter />, <Banners />]}>
          <Pill panel={center} output={output}>
            <TimeText size={13} />
          </Pill>
        </Anchored>
      </view>
    </layer>
  );
}
