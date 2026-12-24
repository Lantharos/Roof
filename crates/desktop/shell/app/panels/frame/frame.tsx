import { onKey, type Child, type Style } from "@lantharos/adler";

import { trackPanel, type PanelKind } from "../../extensions/surfaces.ts";
import { panelOutput } from "../../taskbar/frame/anchors.ts";
import type { Panel } from "./panel.ts";
import { panelRoom, type PanelPlace } from "./placement.ts";

export function PanelPopup(props: { panel: Panel; place: PanelPlace; onParentPress?: (target?: string) => void; children: Child }) {
  onKey((key) => {
    if (key.key === "Escape") props.panel.close();
  });
  return (
    <popup {...props.place} fluidShape="sheet" fluid={props.panel.fluid} onClose={props.panel.dismissed} onParentPress={props.onParentPress}>
      {props.children}
    </popup>
  );
}

export function PanelFrame(props: { surface?: PanelKind; style: Style; onMenu?: (x: number, y: number) => void; children: Child }) {
  const measure = props.surface ? trackPanel(props.surface, panelOutput) : undefined;
  return <view onMenu={props.onMenu} onLayout={measure} style={() => ({ ...props.style, maxHeight: panelRoom() })}>{props.children}</view>;
}
