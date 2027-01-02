import { createSignal, cursor, type Child } from "@lantharos/adler";
import { type LayerPlace, type Output } from "@lantharos/adler/shell";

import { locked } from "../../feeds.ts";
import { dragging } from "./state.ts";

const ROOM: [number, number] = [640, 96];
const FADE_MS = 200;

interface DockedProps {
  output: () => Output;
  at: (width: number, height: number) => [number, number];
  children: (measured: (width: number, height: number) => void) => Child;
}

export function Docked(props: DockedProps) {
  const [size, setSize] = createSignal(ROOM);
  const place = (): LayerPlace => {
    const [width, height] = size();
    const [x, y] = props.at(width, height);
    return { output: props.output().id, level: "overlay", overLock: locked() === true, anchor: ["top", "left"], width, height, exclusiveZone: -1, margin: [y, 0, 0, x] };
  };
  return (
    <layer class="w-full h-full items-center justify-center starting:opacity-0" place={place}>
      <view class="shrink-0" onHover={(entered) => entered && cursor("default")} style={() => ({ opacity: dragging() ? 0.4 : 1, settle: "smooth", settleDuration: FADE_MS })}>
        {props.children((width, height) => setSize([Math.ceil(width), Math.ceil(height)]))}
      </view>
    </layer>
  );
}
