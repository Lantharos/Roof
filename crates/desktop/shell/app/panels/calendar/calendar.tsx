import { after, createEffect, createMemo, createSignal, For, onCleanup, tw, untrack, type AdlerNode } from "@lantharos/adler";

import { accent } from "../../../../../../app/look/accent.ts";
import { addViewport } from "../../../../../../app/focus/focus.ts";
import { Stop } from "../../../../../../app/focus/stop.tsx";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { wheelSteps } from "../../../../../../app/input/wheel.ts";
import { desktop } from "../../feeds.ts";
import { IconButton } from "../../button.tsx";
import { Agenda } from "./agenda.tsx";
import { dateOf, dayNumber, firstOfMonth, isoWeek, localWeekStart, monthIndex, Weeks } from "./days.ts";
import { marks, writable } from "./events.ts";
import { closeEvent, land, newEvent, shown as editing } from "./event/state.ts";

const ROWS = 6;
const PITCH = 33;
const SETTLE_MS = 400;

const monthButton = tw("px-2 py-[7px] rounded-full hover:bg-fill-10 active:squeeze");
const pageButton = tw("p-2 rounded-[10px] hover:bg-fill-10 active:bg-fill-24");
const viewport = tw("relative w-full h-[196px] overflow-hidden");
const cellRest = tw("w-[34px] h-[31px] flex-col items-center pt-1.5 rounded-[17px] hover:bg-fill-10");
const cellSelected = { ...tw("w-[34px] h-[31px] flex-col items-center pt-1.5 rounded-[17px]"), background: accent.buttonHover };
const number = tw("text-[13px]");
const dot = tw("size-1 mt-0.5 rounded-sm");
const heading = tw("grow w-0 flex justify-center pt-0.5 pb-1.5 text-[11px] font-medium text-ink-50");

function weekStart(): number {
  const chosen = desktop()?.weekStart;
  return chosen === "monday" ? 1 : chosen === "sunday" ? 0 : localWeekStart();
}

interface DayProps {
  day: number;
  today: number;
  month: () => number;
  selected: () => number;
  mark: () => string | undefined;
  pick: (day: number) => void;
}

function Day(props: DayProps) {
  const date = dateOf(props.day);
  const chosen = () => props.selected() === props.day;
  const color = () =>
    chosen() ? accent.onButton : monthIndex(date) !== props.month() ? palette["ink-30"] : props.day === props.today ? accent.primary : palette.ink;
  return (
    <view class="grow flex justify-center">
      <Stop style={() => (chosen() ? cellSelected : cellRest)} label={() => date.toLocaleDateString(formats(), { dateStyle: "full" })} press={() => props.pick(props.day)}>
        <view style={() => ({ ...number, color: color(), fontWeight: chosen() || props.day === props.today ? 600 : 400 })}>{date.getDate()}</view>
        <view style={() => ({ ...dot, opacity: props.mark() ? 1 : 0, background: chosen() ? accent.onButton : (props.mark() ?? palette.dot) })} />
      </Stop>
    </view>
  );
}

export function Calendar(props: { close: () => void }) {
  const weeks = createMemo(() => new Weeks(weekStart()));
  const today = dayNumber(new Date());
  const [shown, setShown] = createSignal(monthIndex(new Date()));
  const [picked, setPicked] = createSignal<number | null>(null);
  const target = createMemo(() => weeks().startOf(shown()));
  const base = untrack(target);
  const [span, setSpan] = createSignal<[number, number]>([base, base]);
  const selected = () => {
    const draft = editing();
    return draft?.access === "full" ? draft.day(draft.picking()) : picked() ?? today;
  };
  let settle = () => {};
  onCleanup(() => settle());

  const show = (month: number) => {
    const from = untrack(target);
    setShown(month);
    const to = untrack(target);
    const [low, high] = untrack(span);
    setSpan([Math.min(low, from, to), Math.max(high, from, to)]);
    settle();
    settle = after(SETTLE_MS, () => setSpan([untrack(target), untrack(target)]));
  };

  const go = (day: number) => {
    setPicked(day);
    const month = monthIndex(dateOf(day));
    if (month !== shown()) show(month);
  };

  const pick = (day: number) => {
    const draft = editing();
    if (draft?.access === "full") draft.pickDay(draft.picking(), day);
    else closeEvent();
    go(day);
  };

  createEffect(() => {
    const draft = editing();
    if (draft?.access !== "full") return;
    const day = draft.day(draft.picking());
    untrack(() => go(day));
  });
  createEffect(() => land(go));

  const showToday = () => {
    setPicked(null);
    show(monthIndex(new Date()));
  };

  const scrolled = wheelSteps((steps) => show(shown() + steps));

  const visibleWeeks = createMemo(() => {
    const [low, high] = span();
    return Array.from({ length: high - low + ROWS }, (_, index) => low + index);
  });
  const dayMarks = createMemo(() => {
    const [low, high] = span();
    return marks(weeks().firstDay(low), weeks().firstDay(high + ROWS));
  });
  const title = () => {
    const month = shown();
    const picked = dateOf(selected());
    const marked = monthIndex(picked) === month ? picked : firstOfMonth(month);
    const name = firstOfMonth(month).toLocaleDateString(formats(), { month: "long", year: "numeric" });
    return t("calendar-month-week", { month: name, week: isoWeek(marked) });
  };
  const headings = () =>
    Array.from({ length: 7 }, (_, column) =>
      new Date(2023, 0, 1 + ((weekStart() + column) % 7)).toLocaleDateString(formats(), { weekday: "short" }).slice(0, 2),
    );

  const month = (
    <view placed style={viewport}>
      <view style={() => ({ position: "absolute", inset: [0, 0, null, 0], y: -(target() - base) * PITCH })}>
        <For each={visibleWeeks} by={(week) => `${weekStart()}:${week}`}>
          {(week) => (
            <view style={{ position: "absolute", inset: [(week() - base) * PITCH, 0, null, 0], display: "flex" }}>
              {Array.from({ length: 7 }, (_, column) => {
                const day = weeks().firstDay(week()) + column;
                return <Day day={day} today={today} month={shown} selected={selected} mark={() => dayMarks().get(day)} pick={pick} />;
              })}
            </view>
          )}
        </For>
      </view>
    </view>
  );
  addViewport(month as AdlerNode, null);

  return (
    <view class="flex-col gap-2.5">
      <view class="flex items-center gap-0.5">
        <view class="grow flex">
          <Stop style={monthButton} press={showToday}>
            <view class="text-[13px] font-semibold text-ink">{title}</view>
          </Stop>
        </view>
        {() =>
          writable().length > 0 && (
            <IconButton icon="list-add" label={t("calendar-event-new")} style={pageButton} run={() => newEvent(untrack(selected))} />
          )
        }
        <IconButton icon="go-previous" label={t("calendar-previous-month")} style={pageButton} run={() => show(shown() - 1)} />
        <IconButton icon="go-next" label={t("calendar-next-month")} style={pageButton} run={() => show(shown() + 1)} />
      </view>
      <view class="flex-col gap-0.5" onScroll={scrolled}>
        <view class="flex">
          {() => headings().map((name) => <view style={heading}>{name}</view>)}
        </view>
        {month}
      </view>
      <Agenda day={() => dateOf(selected())} close={props.close} />
    </view>
  );
}
