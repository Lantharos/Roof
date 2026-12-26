import { createMemo, createSignal, measureText, screen, type Accessor, type Child, type Style } from "@lantharos/adler";

import { MINUTE, SECOND, wallClock } from "../../../../../app/session/time.ts";
import { formatLongDate, formatTime, widestTimes, type ClockFormat } from "./clock.ts";
import { FACES, faceStyle } from "./faces.ts";
import { arrange, AWAKE_SCALE, type Size } from "./layout.ts";
import type { LockLook } from "./look.ts";
import type { Progress } from "./wake.ts";

const DATE_STYLE: Style = { fontSize: 20, fontWeight: 500 };
const DATE_ALPHA = "d9";
const AWAKE_DATE_OPACITY = 0.85;
const WIDGETS_RISE = 18;
const SIGN_IN_DROP = 40;
const SIGN_IN_FADE = 1.6;

export interface MonumentProps {
  look: Accessor<LockLook>;
  ink: Accessor<string>;
  format: Accessor<ClockFormat>;
  progress: Accessor<Progress>;
  reserved: Accessor<number>;
  signIn: Child;
  side?: Child;
  widgets?: Child;
}

const clamp = (value: number) => Math.min(1, Math.max(0, value));

function measured(): [Accessor<Size>, (width: number, height: number) => void] {
  const [size, setSize] = createSignal<Size>({ width: 0, height: 0 });
  return [size, (width, height) => setSize({ width, height })];
}

export function Monument(props: MonumentProps) {
  const now = wallClock(() => (props.format().seconds ? SECOND : MINUTE));
  const face = createMemo(() => FACES[props.look().clock]);
  const time = () => formatTime(now(), props.format(), face().stacked);
  const date = () => formatLongDate(now());
  const [signIn, setSignIn] = measured();
  const [side, setSide] = measured();
  const [widgets, setWidgets] = measured();

  const arrangement = createMemo(() => {
    const look = props.look();
    const dateSize = measureText(date(), DATE_STYLE);
    return arrange({
      screen: { ...screen(), height: screen().height - props.reserved() },
      face: face(),
      size: look.clockSize,
      below: look.date === "below",
      places: look.places,
      time: time(),
      widest: widestTimes(props.format(), face()),
      date: { width: dateSize.width, height: dateSize.height },
      signIn: signIn(),
      side: side(),
      widgets: widgets(),
    });
  });

  const settle = () => (props.progress().following ? "follow" : "smooth");
  const shown = () => clamp(props.progress().value);
  const at = ({ x, y }: { x: number; y: number }): Style => ({ position: "absolute", inset: [y, null, null, x] });

  const timeStyle = (): Style => {
    const { time, clockSize } = arrangement();
    return {
      ...at(time),
      ...faceStyle(face(), clockSize),
      color: props.ink(),
      origin: time.origin,
      scale: 1 + (AWAKE_SCALE - 1) * props.progress().value,
      settle: settle(),
    };
  };
  const dateStyle = (): Style => ({
    ...at(arrangement().date),
    ...DATE_STYLE,
    color: `${props.ink()}${DATE_ALPHA}`,
    y: arrangement().dateLift * props.progress().value,
    opacity: 1 - (1 - AWAKE_DATE_OPACITY) * props.progress().value,
    settle: settle(),
  });
  const widgetsStyle = (): Style => ({
    ...at(arrangement().widgets),
    opacity: 1 - shown(),
    y: -WIDGETS_RISE * shown(),
    settle: settle(),
  });
  const signInStyle = (): Style => ({
    ...at(arrangement().signIn),
    opacity: Math.min(1, shown() * SIGN_IN_FADE),
    y: SIGN_IN_DROP * (1 - props.progress().value),
    settle: settle(),
  });
  const sideStyle = (): Style => {
    const { x, y, height } = arrangement().side;
    return { ...at({ x, y }), height, align: "start", clip: true };
  };

  return (
    <>
      <view style={dateStyle}>{date}</view>
      <view style={timeStyle}>{time}</view>
      <view style={widgetsStyle} onLayout={setWidgets}>
        {props.widgets}
      </view>
      <view style={sideStyle}>
        <view onLayout={setSide}>{props.side}</view>
      </view>
      <view style={signInStyle} onLayout={setSignIn}>
        {props.signIn}
      </view>
    </>
  );
}
