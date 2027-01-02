import { For } from "@lantharos/adler";
import { type LayerPlace } from "@lantharos/adler/shell";

import { palette } from "../../../../../../app/look/palette.ts";
import { Card } from "./card.tsx";
import { screenOutput } from "./screen.ts";
import { closeTaskView, closing, opened, placed, progress, following, stacked } from "./state.ts";
import { Strip } from "./strip.tsx";

export { followTaskViewKeys as followTaskView } from "./keys.ts";

export function TaskView() {
  const place = (): LayerPlace => ({
    output: screenOutput()?.id,
    level: "overlay",
    anchor: ["top", "right", "bottom", "left"],
    width: 0,
    height: 0,
    exclusiveZone: -1,
    keyboard: closing() ? "none" : "exclusive",
    input: !closing(),
  });
  return () =>
    opened() && (
      <layer class="w-full h-full" place={place}>
        <view
          style={() => ({
            position: "absolute",
            inset: [0, 0, 0, 0],
            glass: true,
            background: palette.scrim,
            opacity: progress(),
            settle: following() ? "follow" : "snappy",
            starting: { opacity: 0 },
          })}
          onClick={closeTaskView}
        />
        <For each={stacked} by={(card) => card.window.id}>
          {(card) => <Card placed={card} index={() => placed().findIndex((shown) => shown.window.id === card().window.id)} />}
        </For>
        <Strip />
      </layer>
    );
}
