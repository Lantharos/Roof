import { onKey, type Child, type Style } from "@lantharos/adler";

import type { Panel } from "./panel.ts";
import { panelRoom, type PanelPlace } from "./placement.ts";

export function PanelFrame(props: { panel: Panel; place: PanelPlace; shown: Style; leaving: Style; children: Child }) {
  const { side, align, shift, gap } = props.place;
  onKey((key) => {
    if (key.key === "Escape") props.panel.close();
  });
  return (
    <popup side={side} align={align} shift={shift} gap={gap} onClose={props.panel.dismissed}>
      <view style={() => ({ ...(props.panel.leaving() ? props.leaving : props.shown), maxHeight: panelRoom() })}>{props.children}</view>
    </popup>
  );
}
