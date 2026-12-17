import { ExtensionPanel } from "../../extensions/views.tsx";
import { withScheme } from "@lantharos/adler";

import { center, NotificationCenter } from "../center.tsx";
import { PrintPanel } from "../printing/panel.tsx";
import { privacy, PrivacyPanel } from "../privacy/privacy.tsx";
import { quick, QuickSettings } from "../quick/quick.tsx";
import { Start } from "../../start/start.tsx";
import { startShown } from "../../start/state.ts";
import { panelOutput } from "../../taskbar/frame/anchors.ts";
import type { PanelPlace } from "./placement.ts";

export const PANEL_ELEMENTS = ["gust", "tray", "status", "clock"];

function PanelOf(props: { element: string; place: () => PanelPlace }) {
  switch (props.element) {
    case "gust":
      return () => startShown() && <Start place={props.place()} />;
    case "status":
      return () => quick.shown() && <QuickSettings place={props.place()} />;
    case "tray":
      return (
        <>
          {() => privacy.shown() && <PrivacyPanel place={props.place()} />}
          <ExtensionPanel place={props.place} />
          <PrintPanel place={props.place} />
        </>
      );
    case "clock":
      return () => center.shown() && <NotificationCenter place={props.place()} />;
    default:
      return null;
  }
}

export function PanelPopups(props: { output: number; elements: string[]; place: (element: string) => PanelPlace }) {
  const elements = props.elements.filter((element) => PANEL_ELEMENTS.includes(element));
  return () =>
    panelOutput() === props.output &&
    withScheme(null, () => elements.map((element) => <PanelOf element={element} place={() => props.place(element)} />));
}
