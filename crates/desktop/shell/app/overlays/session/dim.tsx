import { createEffect, cursor, For, onCleanup, type Style } from "@lantharos/adler";
import { feed, outputs, type LayerPlace, type Output } from "@lantharos/adler/shell";

interface Fade {
  ms: number;
  farewell: boolean;
}

const fade = feed<Fade | null>("dim");

const shade = (ms: number): Style => ({
  position: "absolute",
  inset: [0, 0, 0, 0],
  background: "#000000",
  opacity: 1,
  starting: { opacity: 0 },
  settle: "smooth",
  settleDuration: ms,
});

const place = (output: Output, farewell: boolean): LayerPlace => ({
  output: output.id,
  level: "overlay",
  anchor: ["top", "right", "bottom", "left"],
  width: 0,
  height: 0,
  exclusiveZone: -1,
  keyboard: farewell ? "exclusive" : "none",
});

export function followDim() {
  createEffect(() => {
    if (!fade()) return;
    cursor("hidden");
    onCleanup(() => cursor("default"));
  });
}

export function Dim() {
  return () => {
    const shown = fade();
    return (
      shown && (
        <For each={outputs} by={(output) => output.id}>
          {(output) => (
            <layer class="w-full h-full relative" place={() => place(output(), shown.farewell)}>
              <view style={shade(shown.ms)} />
            </layer>
          )}
        </For>
      )
    );
  };
}
