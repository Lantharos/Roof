import { createSignal, cursor, onCleanup, onKey, type AdlerNode, type Output, type Style } from "@lantharos/adler";

import { Shot } from "../shot.tsx";
import { close } from "../state.ts";
import { CropFrame } from "./crop.tsx";
import { drawn, erased, ERASER_RADIUS, holdCanvas, inkTool, save, setTool, shot, undo, type Tool } from "./state.ts";
import { Toolbar } from "./toolbar.tsx";

const BACKDROP = "#0000008c";
const DOCKED_BOTTOM = 64;
const TOOL_KEYS: Record<string, Tool> = { p: "pen", h: "highlighter", e: "eraser", c: "crop" };

const shaded = (inset: [number | null, number | null, number | null, number | null], size: Style = {}): Style => ({ position: "absolute", inset, background: BACKDROP, ...size });

export function MarkupKeys() {
  onCleanup(() => cursor("default"));
  onKey((key) => {
    if (key.key === "Escape") return close();
    if (key.key === "Return" || key.key === "KP_Enter") return save();
    if (key.ctrl && key.key.toLowerCase() === "z") return undo();
    const chosen = TOOL_KEYS[key.key];
    if (chosen && !key.ctrl) setTool(chosen);
  });
  return null;
}

function Backdrop(props: { x: number; y: number; width: number; height: number }) {
  const { x, y, width, height } = props;
  return [
    <view style={shaded([0, 0, null, 0], { height: y })} />,
    <view style={shaded([y + height, 0, 0, 0])} />,
    <view style={shaded([y, null, null, 0], { width: x, height })} />,
    <view style={shaded([y, 0, null, x + width], { height })} />,
  ];
}

function Docked(props: { output: () => Output }) {
  const [size, setSize] = createSignal<[number, number]>([0, 0]);
  const style = (): Style => {
    const [width, height] = size();
    const output = props.output();
    return { position: "absolute", inset: [output.height - DOCKED_BOTTOM - height, null, null, Math.round((output.width - width) / 2)] };
  };
  return (
    <view style={style}>
      <Toolbar measured={(width, height) => setSize([Math.ceil(width), Math.ceil(height)])} />
    </view>
  );
}

export function Markup(props: { output: () => Output }) {
  return () => {
    const taken = shot();
    if (!taken) return null;
    if (taken.output !== props.output().id) return <view style={shaded([0, 0, 0, 0])} />;
    const { x, y, width, height } = taken.placement;
    const canvas = <ink style={{ position: "absolute", inset: [0, 0, 0, 0] }} tool={inkTool} eraser={ERASER_RADIUS} onDrawn={drawn} onErased={erased} /> as AdlerNode;
    holdCanvas(canvas);
    return [
      <Backdrop x={x} y={y} width={width} height={height} />,
      <view style={{ position: "absolute", inset: [y, null, null, x], width, height }}>
        {taken.framed && <Shot of={() => taken.picture} place={() => ({ x: 0, y: 0, width, height })} />}
        {canvas}
        <CropFrame size={() => [width, height]} />
      </view>,
      <Docked output={props.output} />,
    ];
  };
}
