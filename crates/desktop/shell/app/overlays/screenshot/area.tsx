import { createMemo, cursor, type Cursor, type Style } from "@lantharos/adler";
import { type Output } from "@lantharos/adler/shell";

import { area, setArea, setDragging, type Area } from "./state.ts";

const SHADE = "#00000080";
const WHITE = "#ffffff";
const BORDER = 2;
const HANDLE = 14;
const EDGE = 12;
const CLICK_GROW = 20;

type Side = { left?: boolean; right?: boolean; top?: boolean; bottom?: boolean };

const SIDES: [Side, Cursor][] = [
  [{ top: true, left: true }, "nw-resize"],
  [{ top: true, right: true }, "ne-resize"],
  [{ bottom: true, left: true }, "sw-resize"],
  [{ bottom: true, right: true }, "se-resize"],
  [{ top: true }, "n-resize"],
  [{ bottom: true }, "s-resize"],
  [{ left: true }, "w-resize"],
  [{ right: true }, "e-resize"],
];

const clamp = (value: number, low: number, high: number) => Math.min(Math.max(value, low), high);

function spanning(output: Output, fromX: number, fromY: number, toX: number, toY: number): Area {
  const [x1, x2] = [clamp(Math.min(fromX, toX), 0, output.width), clamp(Math.max(fromX, toX), 0, output.width)];
  const [y1, y2] = [clamp(Math.min(fromY, toY), 0, output.height), clamp(Math.max(fromY, toY), 0, output.height)];
  return { output: output.id, x: Math.round(x1), y: Math.round(y1), width: Math.max(1, Math.round(x2 - x1)), height: Math.max(1, Math.round(y2 - y1)) };
}

const shaded = (inset: [number | null, number | null, number | null, number | null], size: Style = {}): Style => ({ position: "absolute", inset, background: SHADE, ...size });

function hovered(shape: Cursor) {
  return (entered: boolean) => cursor(entered ? shape : "crosshair");
}

function Shade() {
  const box = () => area()!;
  return [
    <view style={() => shaded([0, 0, null, 0], { height: box().y })} />,
    <view style={() => shaded([box().y + box().height, 0, 0, 0])} />,
    <view style={() => shaded([box().y, null, null, 0], { width: box().x, height: box().height })} />,
    <view style={() => shaded([box().y, 0, null, box().x + box().width], { height: box().height })} />,
  ];
}

function Handles(props: { output: Output }) {
  let origin: Area | null = null;
  const resize = (side: Side) => ({
    start: () => {
      origin = area();
      setDragging(true);
    },
    move: (dx: number, dy: number) => {
      if (!origin) return;
      const left = origin.x + (side.left ? dx : 0);
      const right = origin.x + origin.width + (side.right ? dx : 0);
      const top = origin.y + (side.top ? dy : 0);
      const bottom = origin.y + origin.height + (side.bottom ? dy : 0);
      setArea(spanning(props.output, left, top, right, bottom));
    },
    end: () => setDragging(false),
  });
  const placed = (side: Side): Style => {
    const selected = area()!;
    const corner = (side.left || side.right) && (side.top || side.bottom);
    const size = corner ? HANDLE + EDGE : EDGE;
    const x = side.left ? selected.x - size / 2 : side.right ? selected.x + selected.width - size / 2 : selected.x + size;
    const y = side.top ? selected.y - size / 2 : side.bottom ? selected.y + selected.height - size / 2 : selected.y + size;
    const width = side.left || side.right ? size : Math.max(0, selected.width - 2 * size);
    const height = side.top || side.bottom ? size : Math.max(0, selected.height - 2 * size);
    return { position: "absolute", inset: [y, null, null, x], width, height, align: "center", justify: "center" };
  };
  return SIDES.map(([side, shape]) => {
    const corner = (side.left || side.right) && (side.top || side.bottom);
    return (
      <view style={() => placed(side)} onDrag={resize(side)} onHover={hovered(shape)}>
        {corner && <view style={{ width: HANDLE, height: HANDLE, radius: HANDLE / 2, background: WHITE }} />}
      </view>
    );
  });
}

function Selection(props: { output: Output }) {
  let origin: Area | null = null;
  const move = {
    start: () => {
      origin = area();
      setDragging(true);
    },
    move: (dx: number, dy: number) => {
      if (!origin) return;
      const x = clamp(origin.x + dx, 0, props.output.width - origin.width);
      const y = clamp(origin.y + dy, 0, props.output.height - origin.height);
      setArea({ ...origin, x: Math.round(x), y: Math.round(y) });
    },
    end: () => setDragging(false),
  };
  const style = (): Style => {
    const { x, y, width, height } = area()!;
    return { position: "absolute", inset: [y - BORDER, null, null, x - BORDER], width: width + 2 * BORDER, height: height + 2 * BORDER, borderWidth: BORDER, borderColor: WHITE };
  };
  return <view style={style} onDrag={move} onHover={hovered("move")} />;
}

export function AreaSelector(props: { output: () => Output }) {
  let start: [number, number] = [0, 0];
  let last: [number, number] = [0, 0];
  const draw = {
    start: (x: number, y: number) => {
      start = [x, y];
      setDragging(true);
      setArea(spanning(props.output(), x, y, x, y));
    },
    move: (dx: number, dy: number) => setArea(spanning(props.output(), start[0], start[1], start[0] + dx, start[1] + dy)),
    end: () => setDragging(false),
  };
  const grow = () => {
    const [x, y] = last;
    setArea(spanning(props.output(), x - CLICK_GROW, y - CLICK_GROW, x + CLICK_GROW, y + CLICK_GROW));
  };
  const mine = createMemo(() => area()?.output === props.output().id);
  return (
    <view
      class="w-full h-full relative"
      onDrag={draw}
      onClick={grow}
      onMove={(x, y) => (last = [x, y])}
      onHover={(entered) => entered && cursor("crosshair")}
    >
      {() => (mine() ? [<Shade />, <Selection output={props.output()} />, <Handles output={props.output()} />] : <view style={shaded([0, 0, 0, 0])} />)}
    </view>
  );
}
