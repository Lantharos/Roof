import { type Style } from "@lantharos/adler";

import { palette } from "../../../../../../app/look/palette.ts";
import { barHalo, withInk } from "../ink/scope.ts";
import { BarContent, Frame } from "../surfaces/joined.tsx";
import { STRIP_HEIGHT, type Bar } from "../frame/layout.ts";
import { TimeText } from "../widgets/clock.tsx";
import { StatusIcons } from "../widgets/status.tsx";
import { clampUnit, type Tablet } from "./state.ts";

export { createTablet } from "./state.ts";

const LAYER_SCALE = 0.94;
const HANDLE_WIDTH = 64;
const HANDLE_STRETCH = 0.6;
const HANDLE_FADE = 0.35;

export function TabletContent(props: { output: number; primary: boolean; bar: Bar; tablet: Tablet }) {
  const { output, bar, tablet } = props;
  tablet.arrive();
  const settle = () => (tablet.dragging() ? "follow" : "snappy");
  const carriage = (): Style => ({
    position: "absolute",
    inset: [null, 0, 0, 0],
    height: bar.metrics.thickness + tablet.lift(),
    y: tablet.offset(),
    settle: settle(),
  });
  const shown = () => clampUnit((tablet.progress() - 0.25) / 0.75);
  const content = (): Style => ({ opacity: shown(), scale: LAYER_SCALE + (1 - LAYER_SCALE) * shown() });
  const strip = (): Style => ({
    position: "absolute",
    inset: [0, 0, null, 0],
    height: STRIP_HEIGHT,
    padding: [0, 12, 0, 12],
    align: "center",
    justify: "end",
    opacity: clampUnit(1 - tablet.progress() * 2),
    ...barHalo(bar.edge),
  });
  const handle = (): Style => ({
    width: HANDLE_WIDTH * (1 + tablet.progress() * HANDLE_STRETCH),
    height: 4,
    radius: 2,
    background: palette["ink-40"],
    opacity: Math.max(0, 1 - tablet.progress() / HANDLE_FADE),
    settle: settle(),
  });
  return (
    <view style={carriage}>
      <Frame output={output} bar={bar} style={() => ({ position: "absolute", inset: [0, 0, 0, 0], radius: 0 })} />
      {withInk(bar.edge, () => [
        <BarContent output={output} bar={bar} style={content} />,
        () =>
          !tablet.expanded() && (
            <view style={strip} onClick={tablet.expand} onDrag={tablet.drag}>
              <view style={{ position: "absolute", inset: [0, 0, 0, 0], align: "center", justify: "center" }}>
                <view style={handle} />
              </view>
              <view style={{ direction: "row", align: "center", gap: 10 }}>
                <StatusIcons vertical={false} gap={10} size={14} battery={props.primary} />
                <TimeText size={12} />
              </view>
            </view>
          ),
      ])}
    </view>
  );
}
