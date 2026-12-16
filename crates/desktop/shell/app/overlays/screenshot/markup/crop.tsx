import { cursor, type Cursor, type Style } from "@lantharos/adler";

import { crop, dragCrop, setCrop, tool, type Rect } from "./state.ts";

const SHADE = "#00000080";
const WHITE = "#ffffff";
const BORDER = 2;
const HANDLE = 14;
const NEAR = 10;
const SMALLEST = 16;

type Grip = { cursor: Cursor; west?: boolean; east?: boolean; north?: boolean; south?: boolean };

const clamp = (value: number, low: number, high: number) => Math.min(Math.max(value, low), high);

function gripAt({ x: left, y: top, width, height }: Rect, x: number, y: number): Grip | null {
  const [right, bottom] = [left + width - 1, top + height - 1];
  const reach = HANDLE ** 2;
  const corner = (cornerX: number, cornerY: number) => (cornerX - x) ** 2 + (cornerY - y) ** 2 <= reach;
  if (corner(left, top)) return { cursor: "nw-resize", west: true, north: true };
  if (corner(right, top)) return { cursor: "ne-resize", east: true, north: true };
  if (corner(left, bottom)) return { cursor: "sw-resize", west: true, south: true };
  if (corner(right, bottom)) return { cursor: "se-resize", east: true, south: true };
  const near = (distance: number) => distance >= 0 && distance <= NEAR;
  const [north, south] = [near(top - y), near(y - bottom)];
  const between = y > top && y < bottom;
  if (near(left - x)) {
    if (north) return { cursor: "nw-resize", west: true, north: true };
    if (south) return { cursor: "sw-resize", west: true, south: true };
    if (between) return { cursor: "w-resize", west: true };
  } else if (near(x - right)) {
    if (north) return { cursor: "ne-resize", east: true, north: true };
    if (south) return { cursor: "se-resize", east: true, south: true };
    if (between) return { cursor: "e-resize", east: true };
  } else if (x > left && x < right) {
    if (north) return { cursor: "n-resize", north: true };
    if (south) return { cursor: "s-resize", south: true };
    if (between) return { cursor: "move" };
  }
  return null;
}

function dragged(start: Rect, grip: Grip, [dx, dy]: [number, number], [width, height]: [number, number]): Rect {
  let [left, top, right, bottom] = [start.x, start.y, start.x + start.width, start.y + start.height];
  if (grip.cursor === "move") {
    const x = left + clamp(dx, -left, width - right);
    const y = top + clamp(dy, -top, height - bottom);
    return { ...start, x, y };
  }
  if (grip.west) left = clamp(left + dx, 0, right - SMALLEST);
  if (grip.east) right = clamp(right + dx, left + SMALLEST, width);
  if (grip.north) top = clamp(top + dy, 0, bottom - SMALLEST);
  if (grip.south) bottom = clamp(bottom + dy, top + SMALLEST, height);
  return { x: left, y: top, width: right - left, height: bottom - top };
}

const shaded = (inset: [number | null, number | null, number | null, number | null], size: Style = {}): Style => ({ position: "absolute", inset, background: SHADE, ...size });

function Shade() {
  return [
    <view style={() => shaded([0, 0, null, 0], { height: crop().y })} />,
    <view style={() => shaded([crop().y + crop().height, 0, 0, 0])} />,
    <view style={() => shaded([crop().y, null, null, 0], { width: crop().x, height: crop().height })} />,
    <view style={() => shaded([crop().y, 0, null, crop().x + crop().width], { height: crop().height })} />,
  ];
}

function Handles() {
  const handle = (corner: (shown: Rect) => [number, number]): Style => {
    const [x, y] = corner(crop());
    return { position: "absolute", inset: [y - HANDLE / 2, null, null, x - HANDLE / 2], width: HANDLE, height: HANDLE, radius: HANDLE / 2, background: WHITE };
  };
  const corners: ((shown: Rect) => [number, number])[] = [
    ({ x, y }) => [x, y],
    ({ x, y, width }) => [x + width, y],
    ({ x, y, height }) => [x, y + height],
    ({ x, y, width, height }) => [x + width, y + height],
  ];
  return corners.map((corner) => <view style={() => handle(corner)} />);
}

function Grips(props: { size: () => [number, number] }) {
  let held: { start: Rect; grip: Grip } | null = null;
  let latest = crop();
  const drag = {
    start: (x: number, y: number) => {
      const grip = gripAt(crop(), x, y);
      latest = crop();
      held = grip && { start: latest, grip };
    },
    move: (dx: number, dy: number) => {
      if (!held) return;
      latest = dragged(held.start, held.grip, [dx, dy], props.size());
      dragCrop(latest);
    },
    end: () => {
      if (held) setCrop(latest, held.start);
      held = null;
    },
  };
  const point = (x: number, y: number) => {
    if (!held) cursor(gripAt(crop(), x, y)?.cursor ?? "default");
  };
  return <view style={{ position: "absolute", inset: [0, 0, 0, 0] }} onDrag={drag} onMove={point} onHover={(entered) => entered || cursor("default")} />;
}

export function CropFrame(props: { size: () => [number, number] }) {
  const border = (): Style => {
    const { x, y, width, height } = crop();
    return { position: "absolute", inset: [y, null, null, x], width, height, borderWidth: BORDER, borderColor: WHITE };
  };
  return [
    <Shade />,
    <view style={border} />,
    () => tool() === "crop" && [<Grips size={props.size} />, <Handles />],
  ];
}
