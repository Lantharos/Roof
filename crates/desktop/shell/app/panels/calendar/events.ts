import { controls } from "../../extensions/state.ts";
import { createMemo, feed } from "@lantharos/adler";

import { formats, t } from "../../../../../../app/i18n/index.ts";
import { dateOf, dayNumber } from "./days.ts";

interface ServiceCalendar {
  title: string;
  id: string;
  color: string;
  shown: boolean;
}

interface ServiceEvent {
  id: string;
  calendarId: string;
  title: string;
  start: number;
  end: number;
  allDay: boolean;
  location?: string;
  joinUrl?: string;
  alerts?: number[];
}

export interface CalendarEvent {
  calendarId: string;
  id: string;
  title: string;
  start: number;
  end: number;
  allDay: boolean;
  color: string;
  location?: string;
  joinUrl?: string;
  alerts?: number[];
}

const service = feed<{ calendars: ServiceCalendar[]; events: ServiceEvent[] }>("calendar");

export const calendars = createMemo(() => [
  ...(service()?.calendars.filter(calendar => calendar.shown) ?? []),
  ...(controls()?.filter(item => item.kind === "calendar").map(item => item.info) ?? []),
]);

export const events = createMemo<CalendarEvent[]>(() => {
  const loaded = service();
  const provided = controls()?.filter(item => item.kind === "calendar").flatMap(item => item.events) ?? [];
  if (!loaded) return provided;
  const colors = new Map(loaded.calendars.filter((calendar) => calendar.shown).map((calendar) => [calendar.id, calendar.color]));
  return loaded.events
    .filter((event) => colors.has(event.calendarId))
    .map(event => ({ ...event, color: colors.get(event.calendarId)! }))
    .concat(provided)
    .sort((a, b) => a.start - b.start || a.end - b.end);
});

export function between(from: number, to: number): CalendarEvent[] {
  return events().filter((event) => event.start < to && event.end > from);
}

export function marks(first: number, last: number, include: (event: CalendarEvent) => boolean = () => true): Map<number, string> {
  const found = new Map<number, string>();
  for (const event of between(dateOf(first).getTime(), dateOf(last).getTime())) {
    if (!include(event)) continue;
    const ends = event.end > event.start ? event.end - 1 : event.start;
    const lastDay = Math.min(last - 1, dayNumber(new Date(ends)));
    for (let day = Math.max(first, dayNumber(new Date(event.start))); day <= lastDay; day++) {
      if (!found.has(day)) found.set(day, event.color);
    }
  }
  return found;
}

const sameDay = (time: number, day: Date) => dayNumber(new Date(time)) === dayNumber(day);

export function hoursOf(event: CalendarEvent, day: Date, twelveHour: boolean): string {
  if (event.allDay) return t("calendar-all-day");
  const time = (at: number) => new Date(at).toLocaleTimeString(formats(), { hour: "numeric", minute: "2-digit", hour12: twelveHour });
  const start = sameDay(event.start, day) ? time(event.start) : null;
  const end = sameDay(event.end, day) ? time(event.end) : null;
  if (start && event.end === event.start) return start;
  if (start && end) return t("calendar-event-hours", { start, end });
  if (start) return t("calendar-event-from", { start });
  if (end) return t("calendar-event-until", { end });
  return t("calendar-all-day");
}
