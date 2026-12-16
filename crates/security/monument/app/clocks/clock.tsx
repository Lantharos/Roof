import { after, createSignal, every, onCleanup, type Accessor, type Style } from "@lantharos/adler";

import { formats } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { backdrop, desktop } from "../feeds.ts";
import type { Layout } from "./layout.ts";

const MINUTE = 60_000;
const DATE_ALPHA = "d9";

function minutes(): Accessor<Date> {
  const [now, setNow] = createSignal(new Date());
  let stop = () => {};
  const start = after(MINUTE - (Date.now() % MINUTE), () => {
    setNow(new Date());
    stop = every(MINUTE, () => setNow(new Date()));
  });
  onCleanup(() => {
    start();
    stop();
  });
  return now;
}

const ink = () => backdrop()?.clock ?? palette.ink;
const dateInk = () => {
  const clock = backdrop()?.clock;
  return clock ? `${clock}${DATE_ALPHA}` : palette["ink-85"];
};

export function Clock(props: { layout: Accessor<Layout>; awake: Accessor<boolean> }) {
  const now = minutes();
  const time = () => now().toLocaleTimeString(formats(), { hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour ?? false });
  const date = () => now().toLocaleDateString(formats(), { weekday: "long", month: "long", day: "numeric" });
  const dateStyle = (): Style => ({
    position: "absolute",
    inset: [props.layout().dateTop, 0, null, 0],
    align: "center",
    justify: "center",
    fontSize: 20,
    fontWeight: 500,
    color: dateInk(),
  });
  const timeStyle = (): Style => {
    const { clockTop, clockSize, clockOrigin } = props.layout();
    return {
      position: "absolute",
      inset: [clockTop, 0, null, 0],
      align: "center",
      justify: "center",
      fontSize: clockSize,
      fontWeight: 600,
      tracking: -0.035,
      tabular: true,
      color: ink(),
      origin: [0.5, clockOrigin],
      scale: props.awake() ? 0.5 : 1,
      settle: "smooth",
    };
  };
  return (
    <>
      <view style={dateStyle}>{date}</view>
      <view style={timeStyle}>{time}</view>
    </>
  );
}
