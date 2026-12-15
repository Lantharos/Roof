import { For, outputs, render, type Style } from "@lantharos/adler";

const FADE_MS = 10_000;

const shade: Style = {
  position: "absolute",
  inset: [0, 0, 0, 0],
  background: "#000000",
  opacity: 1,
  starting: { opacity: 0 },
  settle: "smooth",
  settleDuration: FADE_MS,
};

function Shade() {
  return <view style={shade} />;
}

render(() => (
  <view class="w-full h-full relative">
    <Shade />
    <For each={() => outputs().filter((output) => !output.main)} by={(output) => output.id}>
      {(output) => (
        <cover output={output().id} class="w-full h-full relative">
          <Shade />
        </cover>
      )}
    </For>
  </view>
));
