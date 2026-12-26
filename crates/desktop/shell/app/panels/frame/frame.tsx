import { onCleanup, type Child, type Key, type Style } from "@lantharos/adler";

import { leaveFocus, moveFocus } from "../../../../../../app/focus/focus.ts";
import { trackPanel, type PanelKind } from "../../extensions/surfaces.ts";
import { panelOutput } from "../../taskbar/frame/anchors.ts";
import type { Panel } from "./panel.ts";
import { panelRoom, type PanelPlace } from "./placement.ts";

export function PanelPopup(props: { panel: Panel; place: PanelPlace; onParentPress?: (target?: string) => void; children: Child }) {
  const press = (key: Key) => {
    if (!moveFocus(key) && key.key === "Escape") props.panel.close();
  };
  return (
    <popup {...props.place} fluidShape="sheet" fluid={props.panel.fluid} onKey={press} onClose={props.panel.dismissed} onParentPress={props.onParentPress}>
      {props.children}
    </popup>
  );
}

export function PanelFrame(props: { surface?: PanelKind; style: Style; onMenu?: (x: number, y: number) => void; children: Child }) {
  const measure = props.surface ? trackPanel(props.surface, panelOutput) : undefined;
  onCleanup(leaveFocus);
  return <view onMenu={props.onMenu} onLayout={measure} style={() => ({ ...props.style, maxHeight: panelRoom() })}>{props.children}</view>;
}
