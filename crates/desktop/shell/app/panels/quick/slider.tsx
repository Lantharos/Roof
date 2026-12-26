import { after, createMemo, createSignal, motion, onCleanup, tw, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../app/look/accent.ts";
import { Stop } from "../../../../../../app/focus/stop.tsx";
import { t } from "../../../../../../app/i18n/index.ts";
import { IconButton } from "../../button.tsx";
import { Glyph } from "../../glyph.tsx";

const BUBBLE_MS = 900;
const KEY_STEP = 0.1;
const KNOB = 16;
const BUBBLE_WIDTH = 44;
const track = tw("grow p-2 rounded-[10px]");
const iconButton = tw("size-9 flex items-center justify-center rounded-[10px] hover:bg-fill-12");
const chevron = tw("size-3.5 flex rotate-0");
const chevronOpen = tw("size-3.5 flex -rotate-90");
const rail = tw("absolute inset-x-0 top-2 h-1.5 rounded-full overflow-hidden bg-fill-16");
const bubble = tw("w-full py-1 rounded-full bg-bubble text-xs font-semibold tabular-nums text-center text-ink starting:opacity-0");

export interface SliderProps {
  label: () => string;
  icon?: () => string;
  value: () => number;
  set: (value: number) => void;
  toggle?: { label: () => string; run: () => void };
  menu?: { open: () => boolean; toggle: () => void };
}

export function Slider(props: SliderProps) {
  const [dragged, setDragged] = createSignal<number | null>(null);
  const [showing, setShowing] = createSignal(false);
  const [width, setWidth] = createSignal(1);
  const held = createMemo(() => dragged() !== null && motion() === "full");
  let start = 0;
  let hide = () => {};
  onCleanup(() => hide());
  const shown = createMemo(() => Math.min(1, Math.max(0, dragged() ?? props.value())));
  const left = createMemo(() => shown() * width());
  const pivot = createMemo(() => {
    const before = Math.min(KNOB, left());
    const beyond = Math.min(KNOB, width() - left());
    return before / (before + beyond);
  });
  const thumb = (): Style => ({
    width: KNOB,
    height: KNOB,
    radius: KNOB / 2,
    background: accent.primary,
    origin: [pivot(), 0.5],
    scale: held() ? 1.25 : 1,
    settle: held() ? "snappy" : "release",
    settleDuration: held() ? 130 : 240,
  });
  const bubblePosition = (): Style => ({
    position: "absolute",
    width: BUBBLE_WIDTH,
    inset: [-30, null, null, 0],
    x: Math.max(0, Math.min(left() - BUBBLE_WIDTH / 2, width() - BUBBLE_WIDTH)),
    settle: "follow",
  });
  const place = (value: number) => {
    const clamped = Math.min(1, Math.max(0, value));
    if (dragged() === clamped) return;
    setDragged(clamped);
    props.set(clamped);
  };
  const step = (direction: number) => {
    hide();
    place(shown() + direction * KEY_STEP);
    setShowing(true);
    hide = after(BUBBLE_MS, () => {
      setShowing(false);
      setDragged(null);
    });
  };
  const iconName = props.icon ? createMemo(props.icon) : undefined;
  return (
    <view class="flex grow items-center">
      {iconName && (props.toggle
        ? <IconButton icon={iconName} label={props.toggle.label} style={iconButton} run={props.toggle.run} />
        : <view class="size-9 flex items-center justify-center">{() => <Glyph name={iconName()} />}</view>)}
      <Stop role="slider" style={track} label={() => `${props.label()}, ${Math.round(shown() * 100)}%`} step={step}>
        <view
          class="relative w-full h-[22px]"
          onLayout={(measured) => setWidth(Math.max(1, measured))}
          onDrag={{
            start: (x) => {
              hide();
              start = x;
              place(x / width());
              setShowing(true);
            },
            move: (dx) => place((start + dx) / width()),
            end: () => {
              setDragged(null);
              hide = after(BUBBLE_MS, () => setShowing(false));
            },
          }}
        >
          <view style={rail}>
            <view class="absolute inset-0 rounded-full" style={() => ({ x: left() - width(), opacity: width() > 1 ? 1 : 0, settle: "follow", background: accent.primary })} />
          </view>
          <view style={() => ({ position: "absolute", inset: [3, null, null, -KNOB / 2], x: left(), settle: "follow" })}>
            <view style={thumb} />
          </view>
          {() => showing() && (
            <view style={bubblePosition}>
              <view style={bubble}>{() => String(Math.round(shown() * 100))}</view>
            </view>
          )}
        </view>
      </Stop>
      {props.menu ? (
        <IconButton icon="go-next" label={t("quick-settings-show-options")} style={iconButton} run={props.menu.toggle}>
          <view style={() => (props.menu!.open() ? chevronOpen : chevron)}>
            <Glyph name="go-next" size={14} />
          </view>
        </IconButton>
      ) : (
        props.icon && <view class="size-9" />
      )}
    </view>
  );
}
