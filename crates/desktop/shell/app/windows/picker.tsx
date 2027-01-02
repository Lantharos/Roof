import { createEffect, createMemo, createSignal, onKey, type Style } from "@lantharos/adler";
import { controlToplevel, toplevels, type LayerPlace, type Toplevel } from "@lantharos/adler/shell";

import { palette } from "../../../../../app/look/palette.ts";
import { layout } from "../taskbar/frame/screens.ts";
import { locked } from "../feeds.ts";
import { DIRECTIONS, neighbor, type Box } from "./layouts/geometry.ts";
import type { Space } from "./space.ts";
import { pointing } from "../../../../../app/input/pointing.ts";
import { isEnter } from "../../../../../app/input/keys.ts";

type Zone = [number, number, number, number];
const LAYOUTS: Zone[][] = [
  [[0, 0, 6, 12], [6, 0, 6, 12]],
  [[0, 0, 8, 12], [8, 0, 4, 12]],
  [[0, 0, 4, 12], [4, 0, 4, 12], [8, 0, 4, 12]],
  [[0, 0, 6, 6], [6, 0, 6, 6], [0, 6, 6, 6], [6, 6, 6, 6]],
  [[0, 0, 6, 12], [6, 0, 6, 6], [6, 6, 6, 6]],
  [[0, 0, 3, 12], [3, 0, 6, 12], [9, 0, 3, 12]],
];
const WIDTH = 440;
const HEIGHT = 202;
const card = (index: number): Box => ({ x: 12 + (index % 3) * 142, y: 12 + Math.floor(index / 3) * 94, width: 132, height: 84 });
const frame = ({ x, y, width, height }: Box): Style => ({ position: "absolute", inset: [y, null, null, x], width, height });

interface Choice { box: Box; id: number; target?: Box }
interface Picker { output: number; area: Box; choices: Choice[]; snap: boolean }

const [picker, setPicker] = createSignal<Picker | null>(null);
const [selected, setSelected] = createSignal(0);

function portion(area: Box, [x, y, w, h]: Zone, pad = 0): Box {
  const left = (n: number) => Math.round(area.width * n / 12);
  const top = (n: number) => Math.round(area.height * n / 12);
  return {
    x: area.x + left(x) + pad, y: area.y + top(y) + pad,
    width: left(x + w) - left(x) - 2 * pad, height: top(y + h) - top(y) - 2 * pad,
  };
}

export function closePicker() {
  setPicker(null);
}

export function toggleSnap(window?: Toplevel) {
  if (picker()) return closePicker();
  if (!window?.workArea || !window.tileable || window.fullscreen) return;
  const area = window.workArea;
  const choices = LAYOUTS.flatMap((layout, index) => layout.map(zone => ({
    box: portion(card(index), zone, 3), id: window.id, target: portion(area, zone),
  })));
  setSelected(0);
  setPicker({ output: window.output, area, choices, snap: true });
}

export function toggleOverview(window: Toplevel, space: Space) {
  if (picker()) return closePicker();
  const strip = space.strip!;
  const area = space.area;
  const scale = Math.min(0.8, (area.width - 64) / strip.totalWidth);
  const left = area.x + (area.width - strip.totalWidth * scale) / 2;
  const top = area.y + area.height * (1 - scale) / 2;
  const choices = [...strip.layout(0)].map(([id, box]) => ({ id, box: {
    x: left + (box.x - area.x) * scale, y: top + (box.y - area.y) * scale,
    width: box.width * scale, height: box.height * scale,
  } }));
  setSelected(choices.findIndex(choice => choice.id === window.id));
  setPicker({ output: window.output, area, choices, snap: false });
}

function choose({ id, target }: Choice) {
  closePicker();
  if (target) controlToplevel(id, `snap:${target.x},${target.y},${target.width},${target.height}`);
  controlToplevel(id, "activate");
}

export function followPicker() {
  createEffect(() => {
    const open = picker();
    if (!open) return;
    const live = new Set(toplevels().map(window => window.id));
    if (locked() || open.choices.some(choice => !live.has(choice.id))) closePicker();
  });
  onKey(key => {
    const choices = picker()?.choices;
    const current = choices?.[selected()];
    if (!choices || !current) return;
    const direction = DIRECTIONS.find(name => name === key.key.toLowerCase());
    if (direction) setSelected(neighbor(current.box, choices.map(({ box }, index) => [index, box] as const), direction) ?? selected());
    else if (key.key === "Escape") closePicker();
    else if (isEnter(key) || key.key === "space") choose(current);
    else if (key.key === "Tab" || key.key === "ISO_Left_Tab") setSelected((selected() + (key.shift ? -1 : 1) + choices.length) % choices.length);
  });
}

function Choices({ choices }: Picker) {
  const pointer = pointing();
  return choices.map((choice, index) => (
    <view
      style={() => ({
        ...frame(choice.box), radius: choice.target ? 5 : 12, overflow: "hidden",
        background: index === selected() ? palette["ink-75"] : palette["fill-24"],
        padding: choice.target ? undefined : [3, 3, 3, 3],
      })}
      {...pointer.onto(() => setSelected(index))}
      onClick={() => choose(choice)}
    >
      {!choice.target && <preview class="w-full h-full" toplevel={choice.id} />}
    </view>
  ));
}

function ResizePopup() {
  const resizing = createMemo(() => toplevels().find(window => window.interaction?.edges && window.interaction.columns > 0 && window.interaction.rows > 0));
  const [place, setPlace] = createSignal<LayerPlace>({ level: "overlay", width: 120, height: 44 });
  createEffect(() => {
    const window = resizing();
    if (!window?.interaction) return;
    const { x, y, width, height } = window.interaction;
    setPlace({
      output: window.output, level: "overlay", anchor: ["top", "left"], width: 120, height: 44, input: false, exclusiveZone: -1,
      margin: [Math.round(y + height / 2 - 22), 0, 0, Math.round(x + width / 2 - 60)],
    });
  });
  const open = createMemo(() => !!resizing());
  return () => open() && (
    <layer class="w-full h-full" place={place}>
      <view class="w-full h-full items-center justify-center rounded-full glass bg-glass-deep text-ink font-semibold">
        {() => `${resizing()?.interaction?.columns} × ${resizing()?.interaction?.rows}`}
      </view>
    </layer>
  );
}

function snapPosition({ area, output }: Picker): Style {
  const { x, y, width, height } = area;
  const edge = layout(output)?.main.edge;
  const left = edge === "left" ? x + 8 : edge === "right" ? x + width - WIDTH - 8 : x + (width - WIDTH) / 2;
  const top = edge === "top" ? y + 8 : edge === "left" || edge === "right" ? y + (height - HEIGHT) / 2 : y + height - HEIGHT - 8;
  return frame({ x: Math.round(left), y: Math.round(top), width: WIDTH, height: HEIGHT });
}

export function WindowTools() {
  const overlay = () => {
    const open = picker();
    if (!open) return null;
    const place: LayerPlace = {
      output: open.output, level: "overlay", keyboard: "exclusive", exclusiveZone: -1,
      width: 0, height: 0, anchor: ["left", "right", "top", "bottom"],
    };
    return (
      <layer class="w-full h-full items-center justify-center" place={place}>
        <view style={{ position: "absolute", inset: [0, 0, 0, 0], background: open.snap ? undefined : palette.scrim, glass: !open.snap }} onClick={closePicker} />
        {open.snap ? (
          <view class="rounded-2xl glass bg-glass-deep" style={snapPosition(open)}>
            {LAYOUTS.map((_, i) => <view style={{ ...frame(card(i)), radius: 8, background: palette.button }} />)}
            <Choices {...open} />
          </view>
        ) : <Choices {...open} />}
      </layer>
    );
  };
  return <><ResizePopup />{overlay}</>;
}
