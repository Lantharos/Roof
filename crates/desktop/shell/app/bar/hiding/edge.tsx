import type { AutoHide } from "./autohide.ts";
import type { Edge } from "../arrangement/model.ts";
import { alongEdge } from "../frame/place.ts";
import { layout } from "../frame/screens.ts";

const SENSOR = 1;

export function EdgeLayer(props: { output: number; edge: Edge; hide: AutoHide }) {
  const { output, edge, hide } = props;
  const place = () => {
    const current = layout()!;
    const strut = current.autoHide === "never" && current.shown && current.edge === edge;
    const sensing = hide.hiding() && !hide.revealed();
    return alongEdge(output, edge, SENSOR, 0, { exclusiveZone: strut ? current.reserved : -1, input: sensing });
  };
  return (
    <layer class="w-full h-full" place={place}>
      <view style={{ width: "100%", height: "100%" }} onHover={hide.hover} />
    </layer>
  );
}
