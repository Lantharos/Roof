import { workArea } from "../taskbar/frame/screens.ts";
import { createEffect, createMemo, createSignal, feed, forgetImage, outputs, post, untrack, type Key, type Output, type Style, type Child } from "@lantharos/adler";

import { locked } from "../feeds.ts";
import { Clipboard } from "./clipboard.tsx";
import { Emoji } from "./emoji.tsx";
import { clipboardEntries, emojis } from "./index.ts";

type Picker = "emoji" | "clipboard";
interface Spot {
  picker: Picker;
  output: string;
  centered: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
}

const spot = feed<Spot>("picker-spot");
const [current, show] = createSignal<Spot | null>(null);
export const close = () => show(null);
export function togglePicker(picker: Picker) {
  if (current()?.picker === picker) return close();
  if (picker === "emoji") emojis();
  post("picker", { action: "locate", picker });
}

interface Placement {
  width: number;
  height: number;
}

const MARGIN = 8;
const GAP = 6;

function frame(anchor: Spot, output: Output, size: Placement): Style {
  const area = workArea(output);
  const width = Math.min(size.width, area.width - 2 * MARGIN);
  const bottom = area.y + area.height - MARGIN;
  const start = area.y + MARGIN;
  const above = anchor.y - GAP - start;
  const below = bottom - anchor.y - anchor.height - GAP;
  const flip = !anchor.centered && below < size.height && above > below;
  const available = anchor.centered ? bottom - start : Math.max(240, flip ? above : below);
  const height = Math.min(size.height, available, bottom - start);
  const top = anchor.centered ? anchor.y + (anchor.height - height) / 2 : flip ? anchor.y - GAP - height : anchor.y + anchor.height + GAP;
  const left = anchor.centered ? anchor.x + (anchor.width - width) / 2 : anchor.x;
  const x = Math.round(Math.max(area.x + MARGIN, Math.min(left, area.x + area.width - MARGIN - width)));
  const y = Math.round(Math.max(start, Math.min(top, bottom - height)));
  return { position: "absolute", inset: [y, null, null, x], width, height };
}

export interface Panel {
  size: () => Placement;
  key: (key: Key) => void;
  node: Child;
}

function PanelLayer(props: { anchor: Spot; output: Output }) {
  const panel = props.anchor.picker === "emoji" ? Emoji() : Clipboard();
  return <layer class="relative w-full h-full" place={{
    output: props.output.id, level: "overlay", anchor: ["top", "bottom", "left", "right"],
    width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive",
  }} onKey={panel.key}>
    <view class="absolute inset-0" onClick={close} onMenu={close} />
    <view class="flex-col p-2.5 rounded-[25px] glass bg-glass border border-ink/10 overflow-hidden"
      style={() => frame(props.anchor, props.output, panel.size())}>{panel.node}</view>
  </layer>;
}

export function Pickers() {
  let previews: string[] = [];
  createEffect(() => {
    const next = clipboardEntries().flatMap((entry) => entry.kind === "image" ? [entry.src] : []);
    for (const src of previews) if (!next.includes(src)) forgetImage(src);
    previews = next;
  });
  const output = createMemo(() => outputs().find((item) => item.name === current()?.output));
  createEffect(() => {
    const received = spot();
    if (received && !untrack(locked)) show(received);
  });
  createEffect(() => {
    const value = locked() ?? false;
    post("picker", { action: "lock", locked: value });
    if (value) close();
  });
  return () => {
    const screen = output();
    const anchor = current();
    return screen && anchor ? <PanelLayer anchor={anchor} output={screen} /> : null;
  };
}
