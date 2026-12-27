import { createSignal, tw, type Style } from "@lantharos/adler";

import { palette } from "../../../../../../app/look/palette.ts";
import { MINUTE, SECOND, wallClock } from "../../../../../../app/session/time.ts";
import { center } from "../../panels/frame/status.ts";
import type { Slot } from "../dock/dock.tsx";
import { desktop } from "../../feeds.ts";
import { pullPanel } from "../../panels/frame/pull.ts";
import { opened } from "../../panels/frame/panel.ts";
import { SMALLEST } from "../frame/model.ts";
import { usePanelsOn } from "../frame/anchors.ts";
import { statusHalo } from "../ink/scope.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { shownPage } from "../../start/search/access.ts";
import { buttonMenu } from "../menu.ts";
import { openSettings } from "../../panels/quick/state.ts";
import { focusable } from "../keyboard/focus.ts";
import { dateText, narrowDate, narrowText, timeText } from "./clockText.ts";

const hover = tw("hover:bg-hover active:bg-pressed");
const open = tw("bg-pressed hover:bg-pressed active:bg-pressed");
const focused = tw("bg-focus hover:bg-focus active:bg-pressed");

const now = wallClock(() => (desktop()?.taskbar.seconds ? SECOND : MINUTE));

const twelveHour = () => desktop()?.twelveHour ?? false;
const seconds = () => desktop()?.taskbar.seconds ?? false;
const weekday = () => desktop()?.taskbar.weekday ?? false;

export function TimeText(props: { size: number }) {
  return <view style={{ fontSize: props.size, fontWeight: 500, color: palette.ink, tabular: true }}>{() => timeText(now(), twelveHour(), seconds())}</view>;
}

function NarrowText(props: { size: number }) {
  const [room, setRoom] = createSignal(0);
  const [dateWidth, setDateWidth] = createSignal(0);
  const text: Style = { fontSize: props.size, fontWeight: 500, color: palette.ink, tabular: true, textAlign: "center" };
  return (
    <view style={{ direction: "column", align: "center", width: "100%" }} onLayout={(width) => setRoom(width)}>
      <view style={{ ...text, position: "absolute", opacity: 0 }} onLayout={(width) => setDateWidth(width)}>
        {() => narrowDate(now())}
      </view>
      <view style={text}>{() => narrowText(now(), twelveHour(), seconds(), weekday(), dateWidth() <= room())}</view>
    </view>
  );
}

export function Clock(props: { slot: Slot; vertical: boolean }) {
  const { metrics } = props.slot;
  const between = metrics.thickness < SMALLEST ? "\u2002" : "\n";
  const menu = buttonMenu(props.slot, () => !shownPage("language") ? [] : [
    { label: t("taskbar-date-time-settings"), run: () => openSettings("language") },
  ]);
  const toggle = () => {
    usePanelsOn(props.slot.output);
    center.toggle();
  };
  const keyed = focusable({ id: `${props.slot.output}:clock`, output: props.slot.output, edge: props.slot.edge, order: props.slot.order, activate: toggle });
  const frame = (): Style => ({
    ...(opened(center) ? open : keyed() ? focused : hover),
    ...statusHalo(props.slot.edge),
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
        <NarrowText size={metrics.verticalClock} />
      ) : (
        <view style={{ fontSize: metrics.clock, fontWeight: 500, color: palette.ink, tabular: true, textAlign: "end" }}>{() => `${dateText(now(), weekday())}${between}${timeText(now(), twelveHour(), seconds())}`}</view>
      )}
    </view>
  );
}
