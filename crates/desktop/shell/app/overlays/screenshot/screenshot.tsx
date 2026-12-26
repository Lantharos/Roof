import { createMemo, createSignal, cursor, For, onCleanup, outputs, type LayerPlace, type Output, type Style } from "@lantharos/adler";

import { locked } from "../../feeds.ts";
import { AreaSelector } from "./area.tsx";
import { ScreenChooser, WindowChooser } from "./choosers.tsx";
import { followKeys } from "./keys.ts";
import { Markup, MarkupKeys } from "./markup/editor.tsx";
import { marking } from "./markup/state.ts";
import { Panel } from "./panel.tsx";
import { Shot } from "./shot.tsx";
import { area, dragging, mainOutput, mode, recorded, recording, shotsOfOutputs, shown } from "./state.ts";

const GAP = 16;
const DOCKED_BOTTOM = 64;
const FADE_MS = 200;

const place = (output: Output): LayerPlace => ({
  output: output.id,
  level: "overlay",
  overLock: locked() === true,
  anchor: ["top", "right", "bottom", "left"],
  width: 0,
  height: 0,
  exclusiveZone: -1,
  keyboard: output.main ? "exclusive" : "none",
});

const [panelSize, setPanelSize] = createSignal<[number, number]>([0, 0]);

const panelOutput = createMemo(() => (mode() === "area" ? (area()?.output ?? mainOutput()?.id) : mainOutput()?.id));

function panelPlace(output: Output): [number, number] {
  const [width, height] = panelSize();
  const selected = area();
  const centered = (middle: number) => Math.round(Math.min(Math.max(middle - width / 2, GAP), output.width - width - GAP));
  if (mode() !== "area" || !selected) return [centered(output.width / 2), output.height - DOCKED_BOTTOM - height];
  const left = centered(selected.x + selected.width / 2);
  const below = selected.y + selected.height + GAP;
  if (below + height + GAP <= output.height) return [left, below];
  const above = selected.y - GAP - height;
  if (above >= GAP) return [left, above];
  return [left, selected.y + selected.height - GAP - height];
}

function Docked(props: { output: () => Output }) {
  const style = (): Style => {
    const [x, y] = panelPlace(props.output());
    return { position: "absolute", inset: [y, null, null, x], opacity: dragging() ? 0.4 : 1, settle: "smooth", settleDuration: FADE_MS };
  };
  return (
    <view style={style}>
      <Panel measured={(width, height) => setPanelSize([Math.ceil(width), Math.ceil(height)])} />
    </view>
  );
}

function Surface(props: { output: () => Output }) {
  const size = () => ({ x: 0, y: 0, width: props.output().width, height: props.output().height });
  return (
    <layer class="w-full h-full relative starting:opacity-0" place={() => place(props.output())}>
      <Shot of={() => shotsOfOutputs()?.[props.output().name]} place={size} />
      <view style={{ position: "absolute", inset: [0, 0, 0, 0] }}>
        {() => {
          if (marking()) return <Markup output={props.output} />;
          if (mode() === "area") return <AreaSelector output={props.output} />;
          if (mode() === "screen") return <ScreenChooser output={props.output} />;
          return <WindowChooser output={props.output} />;
        }}
      </view>
      {() => !marking() && panelOutput() === props.output().id && <Docked output={props.output} />}
    </layer>
  );
}

function Keys() {
  followKeys();
  onCleanup(() => cursor("default"));
  return null;
}

const RECORDING_SHADE = "#0000004d";

const shadePlace = (output: number): LayerPlace => ({
  output,
  level: "overlay",
  anchor: ["top", "right", "bottom", "left"],
  width: 0,
  height: 0,
  exclusiveZone: -1,
  keyboard: "none",
  input: false,
});

function RecordingShade() {
  return () => {
    const shown = recorded();
    if (!recording() || !shown?.rect) return null;
    const [x, y, width, height] = shown.rect;
    const shade = (inset: [number | null, number | null, number | null, number | null], size: Style = {}): Style => ({ position: "absolute", inset, background: RECORDING_SHADE, ...size });
    return (
      <layer class="w-full h-full relative" place={shadePlace(shown.output)}>
        <view style={shade([0, 0, null, 0], { height: y })} />
        <view style={shade([y + height, 0, 0, 0])} />
        <view style={shade([y, null, null, 0], { width: x, height })} />
        <view style={shade([y, 0, null, x + width], { height })} />
      </layer>
    );
  };
}

export function ScreenshotUi() {
  return [
    <RecordingShade />,
    () =>
      shown() && [
        () => (marking() ? <MarkupKeys /> : <Keys />),
        <For each={outputs} by={(output) => output.id}>
          {(output) => <Surface output={output} />}
        </For>,
      ],
  ];
}
