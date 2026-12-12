import { screen, type Child, type Style } from "@lantharos/adler";

import type { Panel } from "./panel.ts";

const TASKBAR = 48;
const GAP = 12;
const FAR_MARGIN = 14;

export const panelRoom = () => Math.max(0, screen().height - TASKBAR - GAP - FAR_MARGIN);

export function PanelFrame(props: { panel: Panel; shown: Style; leaving: Style; children: Child }) {
  return (
    <popup side="top" align="end" onClose={props.panel.dismissed} class="pb-3">
      <view style={() => ({ ...(props.panel.leaving() ? props.leaving : props.shown), maxHeight: panelRoom() })}>{props.children}</view>
    </popup>
  );
}
