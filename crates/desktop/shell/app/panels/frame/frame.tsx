import { onKey, type Child, type Style } from "@lantharos/adler";

import type { Panel } from "./panel.ts";
import { panelGap, panelRoom, panelSide } from "./placement.ts";

export function PanelFrame(props: { panel: Panel; shown: Style; leaving: Style; children: Child }) {
  onKey((key) => {
    if (key.key === "Escape") props.panel.close();
  });
  return (
    <popup side={panelSide()} align="end" gap={panelGap()} onClose={props.panel.dismissed}>
      <view style={() => ({ ...(props.panel.leaving() ? props.leaving : props.shown), maxHeight: panelRoom() })}>{props.children}</view>
    </popup>
  );
}
