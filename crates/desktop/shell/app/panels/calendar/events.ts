import { controls, type Control } from "../../extensions/state.ts";
import { createMemo } from "@lantharos/adler";
import { feed } from "@lantharos/adler/shell";

import { formats, t } from "../../../../../../app/i18n/index.ts";
import { dateOf, dayNumber } from "./days.ts";
import type { Repeat } from "./event/draft.ts";

export type Access = "full" | "reminder" | "none";

interface ServiceCalendar {
  title: string;
  id: string;
  color: string;
  shown: boolean;
  writable: boolean;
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
  access: Access;
  repeat: Repeat;
  reminder: number | null;
  version: string;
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
  access?: Access;
  repeat?: Repeat;
  reminder?: number | null;
  version?: string;
}

const service = feed<{ calendars: ServiceCalendar[]; events: ServiceEvent[] }>("calendar");

function sameAlerts(a?: number[], b?: number[]) {
  if (a === b) return true;
  if (!a || !b || a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
  return true;
}

function sameEvent(a: CalendarEvent, b: CalendarEvent) {
  return a === b || a.id === b.id && a.calendarId === b.calendarId && a.start === b.start && a.end === b.end
    && a.title === b.title && a.allDay === b.allDay && a.color === b.color && a.location === b.location && a.joinUrl === b.joinUrl
    && sameAlerts(a.alerts, b.alerts);
}

type Provided = Pick<Control, "info" | "events">;

function sameCalendar(a: Provided, b: Provided) {
  if (a.info.id !== b.info.id || a.info.title !== b.info.title || a.info.color !== b.info.color) return false;
  if (a.events === b.events) return true;
  if (a.events.length !== b.events.length) return false;
  for (let i = 0; i < a.events.length; i++) if (!sameEvent(a.events[i]!, b.events[i]!)) return false;
  return true;
}

function extensionCalendars() {
  let previous: Provided[] = [];
  return createMemo(() => {
    const next = (controls() ?? []).filter(item => item.kind === "calendar");
    if (next.length !== previous.length || next.some((item, index) => !sameCalendar(item, previous[index]!))) previous = next;
    return previous;
  });
}

const extensions = extensionCalendars();

export const calendars = createMemo(() => [
  ...(service()?.calendars.filter(calendar => calendar.shown) ?? []),
  ...extensions().map(item => item.info),
]);

export const writable = createMemo(() => service()?.calendars.filter(calendar => calendar.shown && calendar.writable) ?? []);

export const calendarOf = (id: string) => service()?.calendars.find(calendar => calendar.id === id) ?? calendars().find(calendar => calendar.id === id);

export const calendarTitle = (id: string) => calendarOf(id)?.title || t("widget-personal");

export const events = createMemo(() => {
  const loaded = service();
  const provided = extensions().flatMap(item => item.events);
  if (!loaded) return provided;
  const colors = new Map(loaded.calendars.filter((calendar) => calendar.shown).map((calendar) => [calendar.id, calendar.color]));
  return loaded.events
    .filter((event) => colors.has(event.calendarId))
    .map((event): CalendarEvent => ({ ...event, color: colors.get(event.calendarId)! }))
    .concat(provided)
    .sort((a, b) => a.start - b.start || a.end - b.end);
});

export function between(from: number, to: number): CalendarEvent[] {
  return events().filter((event) => event.start < to && Math.max(event.end, event.start + 1) > from);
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
