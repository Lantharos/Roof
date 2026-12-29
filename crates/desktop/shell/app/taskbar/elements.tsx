import { Elements } from "../extensions/views.tsx";
import { createMemo, refreshHover, untrack, withScheme, type Child, type Style } from "@lantharos/adler";

import { Apps, StartButton, type Slot } from "./dock/dock.tsx";
import { Banners } from "../banners/banners.tsx";
import { onButton, panelSide } from "../panels/frame/placement.ts";
import { PanelPopups } from "../panels/frame/popups.tsx";
import { Layouts } from "../tray/layouts.tsx";
import { PrintIndicator } from "../panels/printing/indicator.tsx";
import { Privacy } from "../tray/privacy.tsx";
import { Recording } from "../tray/recording.tsx";
import { Tray } from "../tray/tray.tsx";
import { panelOutput } from "./frame/anchors.ts";
import { BarEdge } from "./frame/edge.tsx";
import { vertical } from "./frame/place.ts";
import { presenceOf } from "./frame/presence.ts";
import { layout } from "./frame/screens.ts";
import { Clock } from "./widgets/clock.tsx";
import { statusHalo } from "./ink/scope.ts";
import { fadeOf } from "./surfaces/fade.ts";
import { Status } from "./widgets/status.tsx";

interface AnchoredProps {
  slot: Slot;
  element: string;
  children: Child;
  style?: () => Style;
  onLayout?: (width: number, height: number) => void;
}

export function Anchored(props: AnchoredProps) {
  const { slot } = props;
  return (
    <view style={() => ({ align: "center", ...props.style?.() })} onLayout={props.onLayout}>
      {props.children}
      {vertical(slot.edge) && !slot.island && (
        <BarEdge slot={slot}>
          <PanelPopups output={slot.output} elements={[props.element]} place={() => onButton(slot.edge)} />
        </BarEdge>
      )}
    </view>
  );
}

function TrayElement(props: { vertical: boolean; slot: Slot }) {
  const side = panelSide(props.slot.edge);
  return (
    <view style={() => ({ direction: props.vertical ? "column" : "row", align: "center", ...statusHalo(props.slot.edge) })}>
      <Elements slot={props.slot} vertical={props.vertical} />
      <Privacy side={side} slot={props.slot} />
      <PrintIndicator side={side} slot={props.slot} />
      <Recording side={side} slot={props.slot} />
      <Layouts side={side} slot={props.slot} />
      <Tray side={side} slot={props.slot} />
    </view>
  );
}

function StartElement({ slot }: { slot: Slot }) {
  const shown = createMemo(() => layout(slot.output)?.startButton);
  return (
    <Anchored slot={slot} element="gust">
      {() => shown() && <StartButton slot={slot} />}
    </Anchored>
  );
}

interface ElementProps {
  name: string;
  slot: Slot;
  vertical: boolean;
  gap: number;
}

function ExtensionElement({ name, slot, vertical, gap }: ElementProps) {
  const { present, leaving } = presenceOf(name);
  let entering = !untrack(present);
  let size = [0, 0];
  const folded = (): Style => {
    if (present()) return {};
    const [width, height] = size;
    return { width, height, margin: vertical ? [0, 0, -height - gap, 0] : [0, -width - gap, 0, 0] };
  };
  const measure = (width: number, height: number) => (size = [width, height]);
  return (
    <Anchored slot={slot} element={name} style={folded} onLayout={measure}>
      {() => {
        if (!present()) return null;
        const fade = fadeOf(leaving, entering);
        if (entering) refreshHover();
        entering = true;
        return (
          <view style={fade.style}>
            <Elements slot={slot} vertical={vertical} id={name} />
          </view>
        );
      }}
    </Anchored>
  );
}

export function Element(props: ElementProps) {
  const { slot, vertical } = props;
  switch (props.name) {
    case "gust":
      return <StartElement slot={slot} />;
    case "dock":
      return <Apps slot={slot} />;
    case "tray":
      return (
        <Anchored slot={slot} element="tray">
          <TrayElement slot={slot} vertical={vertical} />
        </Anchored>
      );
    case "status":
      return (
        <Anchored slot={slot} element="status">
          <Status slot={slot} vertical={vertical} />
        </Anchored>
      );
    case "clock":
      return (
        <Anchored slot={slot} element="clock">
          <Clock slot={slot} vertical={vertical} />
          {() => panelOutput() === slot.output && withScheme(null, () => <Banners />)}
        </Anchored>
      );
    default:
      return <ExtensionElement {...props} />;
  }
}
