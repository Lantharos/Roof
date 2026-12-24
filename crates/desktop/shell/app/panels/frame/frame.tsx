import { trackPanel, type PanelKind } from "../../extensions/surfaces.ts";
import { panelOutput } from "../../taskbar/frame/anchors.ts";
import { onKey, type Child, type Style } from "@lantharos/adler";

import type { Panel } from "./panel.ts";
import { panelRoom, type PanelPlace } from "./placement.ts";

export function PanelFrame(props: { surface?: PanelKind; panel: Panel; place: PanelPlace; style: Style; onMenu?: (x: number, y: number) => void; children: Child }) {
  const measure = props.surface ? trackPanel(props.surface, panelOutput) : undefined;
  onKey((key) => {
    if (key.key === "Escape") props.panel.close();
  });
  return (
    <popup {...props.place} fluidShape="sheet" fluid={props.panel.fluid} onClose={props.panel.dismissed}>
      <view onMenu={props.onMenu} onLayout={measure} style={() => ({ ...props.style, maxHeight: panelRoom() })}>{props.children}</view>
    </popup>
  );
}
