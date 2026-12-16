import { withScheme, type Child } from "@lantharos/adler";

import { center, NotificationCenter } from "../panels/center.tsx";
import { Apps, StartButton, type Slot } from "./dock/dock.tsx";
import { Banners } from "../banners/banners.tsx";
import { quick, QuickSettings } from "../panels/quick/quick.tsx";
import { Start } from "../start/start.tsx";
import { startShown } from "../start/state.ts";
import { Layouts } from "../tray/layouts.tsx";
import { Recording } from "../tray/recording.tsx";
import { Tray } from "../tray/tray.tsx";
import { panelOutput } from "./frame/anchors.ts";
import { layout } from "./frame/screens.ts";
import { Clock } from "./widgets/clock.tsx";
import { statusHalo } from "./ink/scope.ts";
import { Status } from "./widgets/status.tsx";


export function Anchored(props: { slot: Slot; children: Child; popups: () => Child }) {
  return (
    <view style={{ align: "center" }}>
      {props.children}
      {() => panelOutput() === props.slot.output && withScheme(null, props.popups)}
    </view>
  );
}

function Gust(props: { slot: Slot }) {
  return (
    <Anchored slot={props.slot} popups={() => () => startShown() && <Start />}>
      {() => layout()?.startButton && <StartButton slot={props.slot} />}
    </Anchored>
  );
}

function TrayElement(props: { vertical: boolean }) {
  return (
    <view style={() => ({ direction: props.vertical ? "column" : "row", align: "center", ...statusHalo() })}>
      <Recording />
      <Layouts />
      <Tray />
    </view>
  );
}

export function Element(props: { name: string; slot: Slot; vertical: boolean }) {
  const { slot, vertical } = props;
  switch (props.name) {
    case "gust":
      return <Gust slot={slot} />;
    case "dock":
      return <Apps slot={slot} />;
    case "tray":
      return <TrayElement vertical={vertical} />;
    case "status":
      return (
        <Anchored slot={slot} popups={() => () => quick.shown() && <QuickSettings />}>
          <Status slot={slot} vertical={vertical} />
        </Anchored>
      );
    case "clock":
      return (
        <Anchored slot={slot} popups={() => [() => center.shown() && <NotificationCenter />, <Banners />]}>
          <Clock slot={slot} vertical={vertical} />
        </Anchored>
      );
    default:
      return null;
  }
}
