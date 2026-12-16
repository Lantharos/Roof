import { after, createEffect, cursor, feed, For, outputs, render, type Style } from "@lantharos/adler";

interface Fade {
  ms: number;
  hidePointer: boolean;
}

const fade = feed<Fade>("fade");

const shade = (ms: number): Style => ({
  position: "absolute",
  inset: [0, 0, 0, 0],
  background: "#000000",
  opacity: 1,
  starting: { opacity: 0 },
  settle: "smooth",
  settleDuration: ms,
});

function Shade(props: { ms: number }) {
  return <view style={shade(props.ms)} />;
}

createEffect(() => {
  const shown = fade();
  if (shown?.hidePointer) after(shown.ms, () => cursor("hidden"));
});

render(() => (
  <view class="w-full h-full relative">
    {() => {
      const shown = fade();
      return (
        shown && [
          <Shade ms={shown.ms} />,
          <For each={() => outputs().filter((output) => !output.main)} by={(output) => output.id}>
            {(output) => (
              <cover output={output().id} class="w-full h-full relative">
                <Shade ms={shown.ms} />
              </cover>
            )}
          </For>,
        ]
      );
    }}
  </view>
));
