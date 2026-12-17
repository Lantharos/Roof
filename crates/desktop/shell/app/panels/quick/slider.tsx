import { after, createSignal, tw } from "@lantharos/adler";

import { accent } from "../../../../../../app/accent.ts";
import { palette } from "../../../../../../app/palette.ts";
import { Glyph } from "../../glyph.tsx";

const BUBBLE_MS = 900;
const KNOB = 16;
const iconButton = tw("size-9 flex items-center justify-center rounded-[10px] hover:bg-fill-12");
const chevron = tw("size-3.5 flex rotate-0");
const chevronOpen = tw("size-3.5 flex -rotate-90");
const rail = tw("absolute inset-x-0 top-2 h-1.5 rounded-full bg-fill-16");
const bubble = tw("absolute px-[9px] py-1 rounded-full bg-bubble text-xs font-semibold text-ink starting:opacity-0");

export interface SliderProps {
  icon?: () => string;
  value: () => number;
  set: (value: number) => void;
  toggle?: () => void;
  menu?: { open: () => boolean; toggle: () => void };
}

export function Slider(props: SliderProps) {
  const [dragged, setDragged] = createSignal<number | null>(null);
  const [showing, setShowing] = createSignal(false);
  const [width, setWidth] = createSignal(1);
  let start = 0;
  let hide = () => {};
  const shown = () => Math.min(1, Math.max(0, dragged() ?? props.value()));
  const place = (value: number) => {
    const clamped = Math.min(1, Math.max(0, value));
    setDragged(clamped);
    props.set(clamped);
    hide();
    setShowing(true);
    hide = after(BUBBLE_MS, () => setShowing(false));
  };
  const left = () => shown() * width();
  return (
    <view class="flex grow items-center">
      {props.icon && <view style={iconButton} onClick={props.toggle}>
        {() => <Glyph name={props.icon!()} />}
      </view>}
      <view class="grow p-2">
        <view
          class="relative w-full h-[22px]"
          onLayout={(measured) => setWidth(Math.max(1, measured))}
          onDrag={{
            start: (x) => {
              start = x / width();
              place(start);
            },
            move: (dx) => place(start + dx / width()),
            end: () => setDragged(null),
          }}
        >
          <view style={rail} />
          <view style={() => ({ position: "absolute", inset: [8, null, null, 0], width: left(), height: 6, radius: 3, background: accent.primary })} />
          <view style={() => ({ position: "absolute", inset: [3, null, null, left() - KNOB / 2], width: KNOB, height: KNOB, radius: KNOB / 2, background: accent.primary })} />
          {() => showing() && <view style={() => ({ ...bubble, inset: [-30, null, null, left() - 18] })}>{() => String(Math.round(shown() * 100))}</view>}
        </view>
      </view>
      {props.menu ? (
        <view style={iconButton} onClick={props.menu.toggle}>
          <view style={() => (props.menu!.open() ? chevronOpen : chevron)}>
            <Glyph name="go-next" size={14} />
          </view>
        </view>
      ) : (
        props.icon && <view class="size-9" />
      )}
    </view>
  );
}
