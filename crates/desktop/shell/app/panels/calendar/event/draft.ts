import { batch, createSignal } from "@lantharos/adler";

import { writable, type Access, type CalendarEvent } from "../events.ts";
import { dayAt, HOUR, minutesAt, nextHour, timeOn } from "./when.ts";

export type Repeat = "never" | "daily" | "weekly" | "monthly" | "yearly" | "custom";
export type Moment = "start" | "end";
export type Draft = ReturnType<typeof createDraft>;

const DEFAULT_REMINDER = 10;

const typed = (text: string, was?: string) => (text === was ? text : text.trim());

export function createDraft(day: number, event?: CalendarEvent) {
  const [title, setTitle] = createSignal(event?.title ?? "");
  const [allDay, setAllDay] = createSignal(event?.allDay ?? false);
  const [start, setStart] = createSignal(event?.start ?? nextHour(day));
  const [end, setEnd] = createSignal(event ? (event.allDay ? timeOn(Math.max(dayAt(event.start), dayAt(event.end) - 1), 0) : event.end) : nextHour(day) + HOUR);
  const [repeat, setRepeat] = createSignal<Repeat>(event?.repeat ?? "never");
  const [reminder, setReminder] = createSignal<number | null>(event ? event.reminder ?? null : DEFAULT_REMINDER);
  const [calendar, setCalendar] = createSignal(event?.calendarId ?? writable()[0]?.id ?? "");
  const [location, setLocation] = createSignal(event?.location ?? "");
  const [picking, setPicking] = createSignal<Moment>("start");
  const at = { start, end };
  const access: Access = event ? event.access ?? "none" : "full";

  const move = (moment: Moment, day: number, minutes: number) => batch(() => {
    const [days, clock] = [dayAt(end()) - dayAt(start()), minutesAt(end()) - minutesAt(start())];
    const time = timeOn(day, minutes);
    if (moment === "start") {
      setStart(time);
      setEnd(timeOn(day + days, minutes + clock));
    } else {
      setEnd(time);
      if (time < start()) setStart(timeOn(day - days, minutes - clock));
    }
  });

  return {
    event, access, title, setTitle, allDay, repeat, setRepeat, reminder, setReminder, calendar, setCalendar, location, setLocation, picking, setPicking,
    day: (moment: Moment) => dayAt(at[moment]()),
    minutes: (moment: Moment) => minutesAt(at[moment]()),
    pickDay: (moment: Moment, day: number) => move(moment, day, minutesAt(at[moment]())),
    pickTime: (moment: Moment, minutes: number) => move(moment, dayAt(at[moment]()), minutes),
    hold: () => {
      const [from, to] = [start(), end()];
      return () => batch(() => {
        setStart(from);
        setEnd(to);
      });
    },
    toggleAllDay: () => batch(() => {
      if (allDay() && end() - start() < HOUR) setEnd(start() + HOUR);
      setAllDay(!allDay());
    }),
    ready: () => (title().trim() !== "" || event?.title === title()) && calendar() !== "",
    written: () => ({
      calendarId: calendar(),
      title: typed(title(), event?.title),
      start: allDay() ? timeOn(dayAt(start()), 0) : start(),
      end: allDay() ? timeOn(dayAt(end()) + 1, 0) : end(),
      allDay: allDay(),
      repeat: repeat(),
      reminder: reminder(),
      location: typed(location(), event?.location) || null,
    }),
  };
}
