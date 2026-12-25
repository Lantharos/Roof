import { createMemo, open } from "@lantharos/adler";
import { accent } from "../../../../../../app/accent.ts";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import { MINUTE, wallClock } from "../../../../../../app/time.ts";
import { desktop } from "../../feeds.ts";
import { dateOf, dayNumber, localWeekStart } from "../../panels/calendar/days.ts";
import { events, marks, type CalendarEvent } from "../../panels/calendar/events.ts";
import { date, time, type Widget } from "./model.ts";

type Include = (event: CalendarEvent) => boolean;

function Agenda({ now, limit, include }: { now: () => Date; limit: number; include: Include }) {
  const upcoming = createMemo(() => events().filter(event => include(event) && event.end > now().getTime()).slice(0, limit));
  return <view class="flex-col w-full gap-2">
    {() => upcoming().length === 0 ? <view class="text-sm text-quiet">{t("widget-empty")}</view> : upcoming().map(event => {
      const start = new Date(event.start);
      const url = event.joinUrl;
      return <view class="items-center gap-2">
        <view class="w-1 h-8 rounded-full" style={{ background: event.color }} />
        <view class="flex-col grow min-w-0">
          <view class="text-xs text-quiet truncate">{(dayNumber(start) === dayNumber(now()) ? "" : date(start) + " ") + (event.allDay ? t("calendar-all-day") : time(start))}</view>
          <view class="font-semibold text-sm truncate">{event.title}</view>
        </view>
        {url && event.start - now().getTime() <= 900_000 &&
          <view class="rounded-full px-2 py-1 bg-fill-14 text-xs" onClick={() => open(url)}>{t("widget-join")}</view>}
      </view>;
    })}
  </view>;
}

function Month({ now, wide, include }: { now: () => Date; wide: boolean; include: Include }) {
  return () => {
    const day = now();
    const month = new Date(day.getFullYear(), day.getMonth(), 1);
    const start = desktop()?.weekStart === "sunday" ? 0 : desktop()?.weekStart === "monday" ? 1 : localWeekStart();
    const first = wide ? day : month;
    const from = dayNumber(first) - ((first.getDay() + 7 - start) % 7);
    const rows = wide ? 1 : Math.ceil((dayNumber(new Date(day.getFullYear(), day.getMonth() + 1, 1)) - from) / 7);
    const dots = marks(from, from + rows * 7, include);
    return <view class="flex-col items-center gap-1">
      <view class="text-sm font-semibold">{month.toLocaleDateString(formats(), { month: "long", year: "numeric" })}</view>
      {Array.from({ length: rows }, (_, week) => <view>
        {Array.from({ length: 7 }, (_, i) => {
          const n = from + week * 7 + i;
          const date = dateOf(n);
          const today = n === dayNumber(day);
          return <view class="relative rounded-full items-center justify-center text-[11px]" style={{
            width: wide ? 41 : 19, height: wide ? 41 : 16, background: today ? accent.button : undefined,
            color: today ? accent.onButton : undefined, opacity: date.getMonth() === day.getMonth() ? 1 : 0.4,
          }}>
            {date.getDate()}
            {dots.has(n) && <view class="absolute size-1 rounded-full" style={{ inset: [null, null, 0, null], background: dots.get(n) }} />}
          </view>;
        })}
      </view>)}
    </view>;
  };
}

export function Calendar({ current }: Widget) {
  const now = wallClock(() => MINUTE);
  const { builtin, options, size } = current();
  const selected = new Set<string>(JSON.parse(options?.calendars ?? "[]"));
  const include = (event: CalendarEvent) => !selected.size || selected.has(event.calendarId);
  const large = size === "large" || size === "tall";
  if (builtin === "countdown") return () => {
    const next = options?.event ? events().find(event => event.id === options.event) : undefined;
    const until = next ? new Date(next.start) : options?.date ? new Date(options.date + "T" + (options.time || "00:00")) : undefined;
    if (!until) return <view class="text-sm text-quiet">{t("widget-set-date")}</view>;
    const hours = Math.ceil((until.getTime() - now().getTime()) / 3_600_000);
    return <view class="flex-col items-center gap-1">
      <view class="text-[24px] font-semibold">{t(hours > 24 ? "widget-days" : "widget-hours", { count: Math.max(0, hours > 24 ? Math.ceil(hours / 24) : hours) })}</view>
      <view class="text-sm truncate">{options?.label || next?.title || options?.eventName || date(until)}</view>
    </view>;
  };
  if (builtin === "agenda") return <Agenda include={include} now={now} limit={large ? 6 : 2} />;
  return <view class="flex-col w-full items-center gap-4">
    <Month include={include} now={now} wide={size === "wide"} />
    {large && <Agenda include={include} now={now} limit={3} />}
  </view>;
}
