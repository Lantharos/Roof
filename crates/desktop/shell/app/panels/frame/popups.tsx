import { ExtensionPanel } from "../../extensions/popups/panel.tsx";
import { motion, untrack, withScheme, type Style } from "@lantharos/adler";

import { NotificationCenter } from "../center.tsx";
import { PrintPanel } from "../printing/panel.tsx";
import { privacy, PrivacyPanel } from "../privacy/privacy.tsx";
import { QuickSettings } from "../quick/quick.tsx";
import { Start } from "../../start/start.tsx";
import { startShown } from "../../start/state.ts";
import { panelOutput } from "../../taskbar/frame/anchors.ts";
import { PanelPopup } from "./frame.tsx";
import { center, quick, statusPage, statusPanel } from "./status.ts";
import type { PanelPlace } from "./placement.ts";

export const PANEL_ELEMENTS = ["gust", "tray", "status", "clock"];

function PanelOf(props: { element: string; place: () => PanelPlace }) {
  switch (props.element) {
    case "gust":
      return () => startShown() && <Start place={untrack(props.place)} />;
    case "tray":
      return (
        <>
          {() => privacy.shown() && <PrivacyPanel place={untrack(props.place)} />}
          <ExtensionPanel anchor="tray" place={props.place} />
          <PrintPanel place={props.place} />
        </>
      );
    default:
      return <ExtensionPanel anchor={props.element} place={props.place} />;
  }
}

function StatusPopup(props: { elements: string[]; place: (element: string) => PanelPlace }) {
  const order = props.elements.indexOf("clock") - props.elements.indexOf("status");
  const paired = props.elements.includes("clock") && props.elements.includes("status");
  const shown = () => statusPanel.shown() && (paired || props.elements.includes(statusPage()));
  const press = (target?: string) => {
    if (target === "clock") center.toggle();
    else if (target === "status") quick.toggle();
    else statusPanel.close();
  };
  return () => {
    if (!shown()) return;
    let first = true;
    const place = untrack(() => props.place(statusPage()));
    return (
      <PanelPopup panel={statusPanel} place={place} onParentPress={paired ? press : undefined}>
        {() => {
          const clock = statusPage() === "clock";
          const distance = Math.sign(order) * (clock ? 8 : -8);
          const vertical = place.side === "left" || place.side === "right";
          const entry: Style | undefined = first || untrack(motion) !== "full" ? undefined : {
            starting: { opacity: 0.2, ...(vertical ? { y: distance } : { x: distance }) },
          };
          first = false;
          return untrack(() => clock ? <NotificationCenter entry={entry} place={place} /> : <QuickSettings entry={entry} />);
        }}
      </PanelPopup>
    );
  };
}

export function PanelPopups(props: { output: number; elements: string[]; place: (element: string) => PanelPlace }) {
  const elements = props.elements.filter(element => element !== "status" && element !== "clock" && (PANEL_ELEMENTS.includes(element) || element.includes("/")));
  const status = props.elements.includes("status") || props.elements.includes("clock");
  return () =>
    panelOutput() === props.output &&
    withScheme(null, () => <view class="absolute inset-0">
      {status && <StatusPopup elements={props.elements} place={props.place} />}
      {elements.map(element => <PanelOf element={element} place={() => props.place(element)} />)}
    </view>);
}
