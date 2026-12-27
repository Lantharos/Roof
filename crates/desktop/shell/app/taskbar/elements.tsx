import { Elements } from "../extensions/views.tsx";
import { withScheme, type Child } from "@lantharos/adler";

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
import { layout } from "./frame/screens.ts";
import { Clock } from "./widgets/clock.tsx";
import { statusHalo } from "./ink/scope.ts";
import { Status } from "./widgets/status.tsx";

export function Anchored(props: { slot: Slot; element: string; children: Child }) {
  const { slot } = props;
  return (
    <view style={{ align: "center" }}>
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

export function Element(props: { name: string; slot: Slot; vertical: boolean }) {
  const { slot, vertical } = props;
  switch (props.name) {
    case "gust":
      return (
        <Anchored slot={slot} element="gust">
          {() => layout(slot.output)?.startButton && <StartButton slot={slot} />}
        </Anchored>
      );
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
      return (
        <Anchored slot={slot} element={props.name}>
          <Elements slot={slot} vertical={vertical} id={props.name} />
        </Anchored>
      );
  }
}
