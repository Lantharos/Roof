import { createEffect, createMemo, createSignal, For, onKey, tw, type Drag, type Key } from "@lantharos/adler";
import { outputs, post, type LayerPlace } from "@lantharos/adler/shell";
import { Scroller } from "../../../../../../app/controls/scroller.tsx";
import { t } from "../../../../../../app/i18n/index.ts";
import { desktop } from "../../feeds.ts";
import { IconButton } from "../../button.tsx";
import { suppliedPanel } from "../../panels/frame/panel.ts";
import { panelRoom, type PanelPlace } from "../../panels/frame/placement.ts";
import { barWith } from "../../taskbar/frame/layout.ts";
import { alongOf, idOf, islandOf } from "../../taskbar/frame/model.ts";
import { layout } from "../../taskbar/frame/screens.ts";
import { surfaces } from "../surfaces.ts";
import { act, controls, held, type Control } from "../state.ts";
import { movingSurface } from "../views/drag.tsx";
import { editor } from "../../text/entry.tsx";
import { Tree } from "../views/tree.tsx";

const popups = () => controls()?.filter(item => item.kind === "popup") ?? [];
const margin = 12;
const closeButton = tw("size-7 items-center justify-center rounded-full hover:bg-fill-12");
const dismiss = (item: Control) => act(item.control, "close");

function body(current: () => Control, edit: ReturnType<typeof editor>, drag?: Drag) {
  return <>
    {drag && <view class="flex items-center justify-between gap-2" onDrag={drag}>
      <view class="text-sm font-semibold grow text-ink truncate">{() => current().title}</view>
      <IconButton icon="window-close" size={14} label={t("notifications-dismiss")} style={closeButton} run={() => dismiss(current())} />
    </view>}
    <Scroller><Tree current={current} edit={edit} /></Scroller>
  </>;
}

function Panel({ current, place, open }: { current: () => Control; place: PanelPlace; open: () => boolean }) {
  const edit = editor();
  const close = () => dismiss(current());
  onKey(key => key.key === "Escape" ? close() : edit.key(key));
  return <popup {...place} fluidShape="sheet" fluid={open} onClose={close}>
    <view class="flex-col p-4 rounded-3xl glass bg-glass border border-ink/10"
      style={() => ({ width: current().width, maxHeight: panelRoom() })}>
      {body(current, edit)}
    </view>
  </popup>;
}

export function ExtensionPanel(props: { anchor: string; place: () => PanelPlace }) {
  const panel = suppliedPanel(() => popups().find(item => !item.window && item.anchor === props.anchor));
  return <For each={panel.items} by={item => item.control}>
    {current => <Panel current={current} place={props.place()} open={panel.open} />}
  </For>;
}

function taskbarAnchor(output: number, anchor: string | undefined) {
  const shown = layout(output);
  if (!anchor || !shown) return;
  const island = islandOf(shown.arrangement, anchor);
  if (!island) return;
  const { edge, joined } = barWith(shown, anchor);
  const shape = surfaces().find(item => item.id === "taskbar-" + output + "-" + (joined ? "joined-" + edge : idOf(island)));
  if (!shape) return;
  return { ...shape, along: alongOf(island.spot) };
}

function floating(current: () => Control, output: number) {
  const { position, placement, window } = current();
  const { work, x, y } = placement!;
  const bar = taskbarAnchor(output, current().anchor);
  const width = Math.min(current().width!, work.width - margin * 2);
  const maxHeight = work.height - margin * 2;
  const [height, setHeight] = createSignal(1);
  const [offset, move] = createSignal({ x: 0, y: 0 });
  const origin = () => {
    const [left, top] = [work.x + margin, work.y + margin];
    const [across, down] = [work.width - width - 2 * margin, maxHeight - height()];
    if (bar) {
      const fraction = bar.along === "start" ? 0 : bar.along === "end" ? 1 : 0.5;
      const ox = bar.edge === "left" ? bar.x + bar.width + margin : bar.edge === "right" ? bar.x - width - margin : bar.x + fraction * (bar.width - width);
      const oy = bar.edge === "top" ? bar.y + bar.height + margin : bar.edge === "bottom" ? bar.y - height() - margin : bar.y + fraction * (bar.height - height());
      return {
        x: Math.round(Math.max(work.x, Math.min(work.x + work.width - width, ox))),
        y: Math.round(Math.max(work.y, Math.min(work.y + work.height - height(), oy))),
      };
    }
    const at = position === "pointer";
    const horizontal = position?.includes("left") ? 0 : position?.includes("right") ? 1 : 0.5;
    const vertical = position?.includes("top") ? 0 : position?.includes("bottom") ? 1 : 0.5;
    return {
      x: Math.round(at ? Math.max(left, Math.min(left + across, x)) : left + horizontal * across),
      y: Math.round(at ? Math.max(top, Math.min(top + down, y)) : top + vertical * down),
    };
  };
  const edit = editor();
  function key(event: Key) {
    if (event.key === "Escape") dismiss(current());
    else edit.key(event);
  }
  if (!window) {
    return <layer class="relative w-full h-full" onKey={key} place={() => ({
      output, width: 0, height: 0, exclusiveZone: -1, level: "overlay", keyboard: "exclusive",
      anchor: ["top", "left", "right", "bottom"],
    })}>
      <view class="absolute inset-0" onClick={() => dismiss(current())} />
      <view class="absolute flex-col p-4 rounded-3xl glass bg-glass border border-ink/10"
        style={() => ({ inset: [origin().y, null, null, origin().x], width, maxHeight })}
        onLayout={(_, h) => setHeight(Math.ceil(h))}>
        {body(current, edit)}
      </view>
    </layer>;
  }
  const space = (): LayerPlace => ({
    output, width, height: height(), exclusiveZone: -1, level: "overlay", anchor: ["top", "left"],
    keyboard: "onDemand",
    margin: [origin().y + offset().y, 0, 0, origin().x + offset().x],
  });
  const moving = movingSurface(space, ({ dx, dy }) => {
    const left = origin().x + offset().x + dx;
    const top = origin().y + offset().y + dy;
    if (left + width / 2 < work.x || left + width / 2 > work.x + work.width ||
        top + height() / 2 < work.y || top + height() / 2 > work.y + work.height) dismiss(current());
    else move({
      x: Math.max(work.x, Math.min(work.x + work.width - width, left)) - origin().x,
      y: Math.max(work.y, Math.min(work.y + work.height - height(), top)) - origin().y,
    });
  });
  const frame = (fields: ReturnType<typeof editor>) => (
    <view class="absolute flex-col px-4 pb-4 pt-2 gap-2 rounded-3xl glass bg-glass border border-ink/10"
      style={{ inset: [0, null, null, 0], width, maxHeight }} onLayout={(_, h) => setHeight(Math.ceil(h))}>
      {body(current, fields, moving.drag)}
    </view>
  );
  return <>
    <layer class="relative w-full h-full" place={space} onKey={key} style={moving.opacity}>
      {frame(edit)}
    </layer>
    {moving.copy(() => frame(editor()))}
  </>;
}

export function FloatingPopups() {
  let known = new Set<number>();
  createEffect(() => {
    const active = popups();
    for (const popup of active) {
      if (popup.chime && !known.has(popup.control) && desktop()?.showBanners && !held("")) {
        post("chime", { notification: "message-new-instant" });
      }
    }
    known = new Set(active.map(item => item.control));
  });
  const ready = createMemo(() => popups().filter(item => item.placement && outputs().some(o => o.name === item.placement!.display)));
  return <For each={ready} by={item => item.control}>
    {current => floating(current, outputs().find(screen => screen.name === current().placement!.display)!.id)}
  </For>;
}
