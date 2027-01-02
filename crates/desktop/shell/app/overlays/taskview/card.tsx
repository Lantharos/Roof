import { createSignal, motion, symbol, type Accessor, type Style } from "@lantharos/adler";
import { controlToplevel } from "@lantharos/adler/shell";

import { palette } from "../../../../../../app/look/palette.ts";
import { dragging, dropWindow, endDrag, moveDrag, startDrag } from "./drag.ts";
import { CARD_HEADER, closeOnto, focused, following, progress, type Placed } from "./state.ts";

const TAP_MS = 83;
const CLOSE_HOVER = "#eb4646e6";
const WHITE = "#ffffff";

const ownIcon = (placed: Placed) => placed.window.icon || placed.window.windowIcon;

export function activate(placed: Placed) {
  controlToplevel(placed.window.id, "activate");
  closeOnto(placed.window.id);
}

export function closeWindow(placed: Placed) {
  controlToplevel(placed.window.id, "close");
}

export function Card(props: { placed: Accessor<Placed>; index: Accessor<number> }) {
  const [hovered, setHovered] = createSignal(false);
  const revealed = () => hovered() || focused() === props.index();
  const settle = () => (following() ? "follow" : "snappy");
  const moved = () => {
    const drag = dragging();
    return drag?.moved && drag.id === props.placed().window.id ? drag.offset : null;
  };
  const frame = (): Style => {
    const { slot, origin, window } = props.placed();
    const fade = window.minimized || motion() !== "full";
    const away = fade ? 0 : 1 - progress();
    const offset = moved();
    return {
      position: "absolute",
      inset: [slot.y, null, null, slot.x],
      width: slot.width,
      height: slot.height,
      direction: "column",
      radius: 14,
      origin: [0, 0],
      x: offset ? offset[0] : origin.x * away,
      y: offset ? offset[1] : origin.y * away,
      scale: offset ? 1 : 1 + (origin.scale - 1) * away,
      opacity: offset ? 0.35 : fade ? progress() : 1,
      background: focused() === props.index() ? palette.button : undefined,
      hover: { background: palette.button },
      settle: offset ? "follow" : settle(),
      starting: fade ? { opacity: 0 } : origin,
    };
  };
  return (
    <view
      style={frame}
      onClick={() => activate(props.placed())}
      onMiddleClick={() => closeWindow(props.placed())}
      onHover={setHovered}
      onDrag={{
        start: (x, y) => startDrag(props.placed(), x, y),
        move: moveDrag,
        end: () => endDrag(dropWindow),
      }}
    >
      <view style={() => ({ height: CARD_HEADER, direction: "row", align: "center", gap: 8, padding: [0, 4, 6, 6], opacity: progress(), settle: settle(), starting: { opacity: 0 } })}>
        {() =>
          ownIcon(props.placed()) ? (
            <image class="size-4" src={ownIcon(props.placed())} fit="contain" />
          ) : (
            <image class="size-4 tint-ink" src={symbol("application-x-executable")} fit="contain" />
          )
        }
        <view class="w-0 grow text-[13px] font-medium text-ink truncate">{() => props.placed().window.title || props.placed().window.name}</view>
        <view
          style={() => ({ width: 24, height: 24, radius: 12, align: "center", justify: "center", background: palette.hover, hover: { background: CLOSE_HOVER }, group: true, opacity: revealed() ? 1 : 0, settle: "smooth", settleDuration: TAP_MS })}
          onClick={() => closeWindow(props.placed())}
        >
          <image style={{ width: 14, height: 14, tint: palette.ink, groupHover: { tint: WHITE } }} src={symbol("window-close")} fit="contain" />
        </view>
      </view>
      <preview toplevel={props.placed().window.id} style={() => ({ width: props.placed().slot.width, height: props.placed().slot.height - CARD_HEADER })} />
    </view>
  );
}
