import { crosshair, createSignal, For, onCleanup, onKey, outputs, post, tw, type Output } from "@lantharos/adler";

import { loupe } from "./feeds.ts";

const CELL = 10;
const REACH = 5;
const SIDE = CELL * (REACH * 2 + 1);
const GAP = 24;
const CENTER = (REACH * 2 + 1) * REACH + REACH;
const stack = tw("flex-col items-center gap-2");
const grid = tw("rounded-2xl");
const swatch = tw("size-3 rounded-full");
const hex = tw("text-xs font-medium text-ink");

interface Pointer {
  output: Output;
  x: number;
  y: number;
}

export function Pick() {
  const [pointer, setPointer] = createSignal<Pointer | undefined>(undefined);
  crosshair(true);
  onCleanup(() => crosshair(false));
  onKey((key) => {
    if (key.key === "Escape") post("answer", {});
  });
  const at = (output: Output) => {
    const shown = pointer();
    return shown && { output: output.name, x: shown.x, y: shown.y, width: output.width, height: output.height };
  };
  const follow = (output: Output) => (x: number, y: number) => {
    setPointer({ output, x, y });
    post("look", at(output));
  };
  const surface = (output: Output) => (
    <view class="w-full h-full relative" onMove={follow(output)} onClick={() => post("pick", at(output))}>
      {() => pointer()?.output.id === output.id && <Loupe pointer={pointer()!} />}
    </view>
  );
  const main = () => outputs().find((output) => output.main);
  return (
    <view class="w-full h-full">
      {() => main() && surface(main()!)}
      <For each={() => outputs().filter((output) => !output.main)} by={(output) => output.id}>
        {(output) => <cover output={output().id} class="w-full h-full">{surface(output())}</cover>}
      </For>
    </view>
  );
}

function Loupe(props: { pointer: Pointer }) {
  const place = () => {
    const { output, x, y } = props.pointer;
    const width = SIDE + 12;
    const left = x + GAP + width > output.width ? x - GAP - width : x + GAP;
    const top = y + GAP + width + 36 > output.height ? y - GAP - width - 36 : y + GAP;
    return { ...stack, position: "absolute" as const, inset: [top, null, null, left] as [number, null, null, number] };
  };
  return (
    <view style={place}>
      <view class="p-1.5 rounded-[22px] glass bg-glass-deep">
        <view style={{ ...grid, clip: true, width: SIDE, height: SIDE, wrap: true, direction: "row" }}>
          {Array.from({ length: (REACH * 2 + 1) ** 2 }, (_, index) => (
            <view
              style={() => ({
                width: CELL,
                height: CELL,
                background: loupe()?.grid[index] ?? "#00000000",
                borderWidth: index === CENTER ? 1 : 0,
                borderColor: "#ffffff",
              })}
            />
          ))}
        </view>
      </view>
      <view class="h-7 px-3 flex items-center gap-2 rounded-full glass bg-glass-deep">
        <view style={() => ({ ...swatch, background: loupe()?.color ?? "#00000000" })} />
        <view style={{ ...hex, tabular: true }}>
          {() => loupe()?.color ?? ""}
        </view>
      </view>
    </view>
  );
}
