import { workArea } from "../taskbar/frame/screens.ts";
import { createEffect, createSignal, For, forgetImage, untrack, type Child, type Key } from "@lantharos/adler";
import { feed, outputs, post, type Output } from "@lantharos/adler/shell";

import { locked } from "../feeds.ts";
import { areaPlace, Modal, type Area } from "../modal.tsx";
import { suppliedPanel } from "../panels/frame/panel.ts";
import { Clipboard } from "./clipboard.tsx";
import { Emoji } from "./emoji.tsx";
import { clipboardEntries, emojis } from "./index.ts";

type Picker = "emoji" | "clipboard";
interface Spot extends Area {
  picker: Picker;
  output: string;
  centered: boolean;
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
const GAP = 10;
const LEAST = 240;

/** The room for a picker next to the caret, on the side it fits on. */
function room(anchor: Spot, output: Output, { width, height }: Placement) {
  const area = workArea(output);
  const whole = area.height - 2 * MARGIN;
  const above = anchor.y - GAP - area.y - MARGIN;
  const below = area.y + area.height - MARGIN - anchor.y - anchor.height - GAP;
  const side = below < height && above > below ? "top" as const : "bottom" as const;
  const available = anchor.centered ? whole : Math.min(whole, Math.max(LEAST, above, below));
  return { side, width: Math.min(width, area.width - 2 * MARGIN), height: Math.min(height, available) };
}

export interface Panel {
  size: () => Placement;
  key: (key: Key) => void;
  node: Child;
}

function PickerPopup(props: { anchor: Spot; output: Output; open: () => boolean }) {
  const { anchor, output, open } = props;
  const panel = anchor.picker === "emoji" ? Emoji() : Clipboard();
  const fitted = () => room(anchor, output, panel.size());
  const body = <view class="flex-col p-2.5 rounded-[25px] glass bg-glass border border-ink/10 overflow-hidden"
    style={() => ({ width: fitted().width, height: fitted().height })}>{panel.node}</view>;
  if (anchor.centered) return <Modal output={output.id} over={anchor} open={open} onKey={panel.key} onClose={close}>{body}</Modal>;
  return <layer class="w-full h-full" place={areaPlace(output.id, anchor)}>
    <popup side={untrack(fitted).side} gap={GAP} fromCenter fluid={open} onKey={panel.key} onClose={close}>{body}</popup>
  </layer>;
}

export function Pickers() {
  let previews: string[] = [];
  createEffect(() => {
    const next = clipboardEntries().flatMap((entry) => entry.kind === "image" ? [entry.src] : []);
    for (const src of previews) if (!next.includes(src)) forgetImage(src);
    previews = next;
  });
  const modal = suppliedPanel(() => {
    const anchor = current();
    const output = anchor && untrack(outputs).find((item) => item.name === anchor.output);
    return output && { anchor, output };
  });
  createEffect(() => {
    const received = spot();
    if (received && !untrack(locked)) show(received);
  });
  createEffect(() => {
    const value = locked() ?? false;
    post("picker", { action: "lock", locked: value });
    if (value) close();
  });
  return <For each={modal.items} by={(shown) => shown.anchor}>
    {(shown) => <PickerPopup anchor={shown().anchor} output={shown().output} open={modal.open} />}
  </For>;
}
