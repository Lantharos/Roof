import { after, createEffect, createSignal, cursor, feed, For, onCleanup, outputs, type LayerPlace, type Output, type Style } from "@lantharos/adler";

interface Fade {
  ms: number;
  farewell: boolean;
}

const LIFT_MS = 560;
const uncover = feed<boolean>("uncover");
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
    const shown = fade();
    if (!shown?.farewell) return;
    onCleanup(after(shown.ms, () => cursor("hidden")));
    onCleanup(() => cursor("default"));
  });
}

export function Uncover() {
  const [finished, setFinished] = createSignal(false);
  createEffect(() => {
    if (uncover() && outputs().length) onCleanup(after(LIFT_MS, () => setFinished(true)));
  });
  return () =>
    !finished() && uncover() && (
      <For each={outputs} by={(output) => output.id}>
        {(output) => (
          <layer class="w-full h-full relative" place={() => place(output(), false)}>
            <view
              class="absolute inset-0"
              style={() => ({
                glass: true,
                starting: { y: 0 },
                y: -output().height,
                settle: "smooth",
                settleDuration: LIFT_MS,
              })}
            />
          </layer>
        )}
      </For>
    );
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
