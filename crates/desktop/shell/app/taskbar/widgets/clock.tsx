import { after, createEffect, createMemo, createSignal, every, onCleanup, tw, type Style } from "@lantharos/adler";

import { palette } from "../../../../../../app/palette.ts";
import { center } from "../../panels/frame/status.ts";
import type { Slot } from "../dock/dock.tsx";
import { desktop } from "../../feeds.ts";
import { pullPanel } from "../../panels/frame/pull.ts";
import { opened } from "../../panels/frame/panel.ts";
import { usePanelsOn } from "../frame/anchors.ts";
import { statusHalo } from "../ink/scope.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { shownPage } from "../../start/search/access.ts";
import { buttonMenu } from "../menu.ts";
import { openSettings } from "../../panels/quick/state.ts";
import { focusable } from "../keyboard/focus.ts";
import { dateText, narrowDate, narrowText, timeText } from "./clockText.ts";

const SECOND = 1000;
const MINUTE = 60_000;

const hover = tw("hover:bg-hover active:bg-pressed");
const open = tw("bg-pressed hover:bg-pressed active:bg-pressed");
const focused = tw("bg-focus hover:bg-focus active:bg-pressed");

function ticking(step: () => number) {
  const [now, setNow] = createSignal(new Date());
  createEffect(() => {
    const period = step();
    let stop = () => {};
    const start = after(period - (Date.now() % period), () => {
      setNow(new Date());
      stop = every(period, () => setNow(new Date()));
    });
    setNow(new Date());
    onCleanup(() => {
      start();
      stop();
    });
  });
  return now;
}

let sharedClock: (() => Date) | undefined;

export function clockNow() {
  if (!sharedClock) {
    const step = createMemo(() => (desktop()?.taskbar.seconds ? SECOND : MINUTE));
    sharedClock = ticking(step);
  }
  return sharedClock;
}

const twelveHour = () => desktop()?.twelveHour ?? false;
const seconds = () => desktop()?.taskbar.seconds ?? false;
const weekday = () => desktop()?.taskbar.weekday ?? false;

export function TimeText(props: { size: number }) {
  const now = clockNow();
  return <view style={{ fontSize: props.size, fontWeight: 500, color: palette.ink, tabular: true }}>{() => timeText(now(), twelveHour(), seconds())}</view>;
}

function NarrowText(props: { now: () => Date; size: number }) {
  const [room, setRoom] = createSignal(0);
  const [dateWidth, setDateWidth] = createSignal(0);
  const text: Style = { fontSize: props.size, fontWeight: 500, color: palette.ink, tabular: true, textAlign: "center" };
  return (
    <view style={{ direction: "column", align: "center", width: "100%" }} onLayout={(width) => setRoom(width)}>
      <view style={{ ...text, position: "absolute", opacity: 0 }} onLayout={(width) => setDateWidth(width)}>
        {() => narrowDate(props.now())}
      </view>
      <view style={text}>{() => narrowText(props.now(), twelveHour(), seconds(), weekday(), dateWidth() <= room())}</view>
    </view>
  );
}

export function Clock(props: { slot: Slot; vertical: boolean }) {
  const now = clockNow();
  const { metrics } = props.slot;
  const menu = buttonMenu(props.slot, () => !shownPage("language") ? [] : [
    { label: t("taskbar-date-time-settings"), run: () => openSettings("language") },
  ]);
  const toggle = () => {
    usePanelsOn(props.slot.output);
    center.toggle();
  };
  const keyed = focusable({ id: `${props.slot.output}:clock`, output: props.slot.output, order: props.slot.order, activate: toggle });
  const frame = (): Style => ({
    ...(opened(center) ? open : keyed() ? focused : hover),
    ...statusHalo(),
    direction: "column",
    justify: "center",
    align: props.vertical ? "center" : "end",
    radius: metrics.buttonRadius,
    ...(props.vertical ? { width: metrics.button, padding: [8, 0, 8, 0] } : { height: metrics.button, padding: [0, metrics.padding, 0, metrics.padding] }),
  });
  return (
    <view popupTarget="clock" style={frame} onMenu={menu.show} onClick={toggle} onDrag={pullPanel(props.slot, center)}>
      {menu.view}
      {props.vertical ? (
        <NarrowText now={now} size={metrics.verticalClock} />
      ) : (
        <view style={{ fontSize: metrics.clock, fontWeight: 500, color: palette.ink, tabular: true, textAlign: "end" }}>{() => `${dateText(now(), weekday())}\n${timeText(now(), twelveHour(), seconds())}`}</view>
      )}
    </view>
  );
}
