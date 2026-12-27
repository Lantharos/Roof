import { batch, createSignal } from "@lantharos/adler";

import { formats } from "../../../../../../../app/i18n/index.ts";
import { writable, type Access, type CalendarEvent } from "../events.ts";
import { ruleOf, type Pattern } from "../phrase/pattern.ts";
import { plan, type Planned } from "../phrase/phrase.ts";
import { dayAt, HOUR, minutesAt, nextHour, timeOn } from "./when.ts";

export type Repeat = "never" | "daily" | "weekly" | "monthly" | "yearly" | "custom";
export type Moment = "start" | "end";
export type Draft = ReturnType<typeof createDraft>;

const DEFAULT_REMINDER = 10;
const DEFAULT_ALL_DAY_REMINDER = -540;

const typed = (text: string, was?: string) => (text === was ? text : text.trim());

/** A new event's title can say when it is: until it's left, the rest of the draft follows it. */
export function createDraft(day: number, event?: CalendarEvent, planned?: Planned) {
  const [title, setTitle] = createSignal(event?.title ?? "");
  const [allDay, setAllDay] = createSignal(event?.allDay ?? false);
  const [start, setStart] = createSignal(event?.start ?? nextHour(day));
  const [end, setEnd] = createSignal(event ? (event.allDay ? timeOn(Math.max(dayAt(event.start), dayAt(event.end) - 1), 0) : event.end) : nextHour(day) + HOUR);
  const [repeat, setRepeat] = createSignal<Repeat>(event?.repeat ?? "never");
  const [pattern, setPattern] = createSignal<Pattern | null>(null);
  const [reminder, setReminder] = createSignal<number | null>(event ? event.reminder ?? null : DEFAULT_REMINDER);
  const [calendar, setCalendar] = createSignal(event?.calendarId ?? writable()[0]?.id ?? "");
  const [location, setLocation] = createSignal(event?.location ?? "");
  const [picking, setPicking] = createSignal<Moment>("start");
  const [followed, follow] = createSignal<Planned | null>(null);
  const at = { start, end };
  const name = () => followed()?.title ?? title();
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

  const reset = () => {
    const first = nextHour(day);
    setAllDay(false);
    setStart(first);
    setEnd(first + HOUR);
    chooseRepeat("never");
    setReminder(DEFAULT_REMINDER);
  };

  const chooseRepeat = (chosen: Repeat, by: Pattern | null = null) => batch(() => {
    setRepeat(chosen);
    setPattern(by);
  });

  const apply = ({ when, reminds, repeat, pattern, reminder }: Planned) => {
    reset();
    if (when) {
      setAllDay(when.allDay);
      setStart(when.start);
      setEnd(when.allDay ? timeOn(dayAt(when.end) - 1, 0) : when.end);
    } else if (reminds) setEnd(start());
    chooseRepeat(repeat, pattern);
    setReminder(reminder);
  };

  let following = !event;
  const read = (text: string) => batch(() => {
    setTitle(text);
    if (!following) return;
    const found = plan(text, Date.now(), formats());
    if (found.when || found.asked) {
      apply(found);
      follow(found);
    } else if (followed()) {
      reset();
      follow(null);
    }
  });

  const settle = () => {
    const found = followed();
    if (!found) return;
    following = false;
    batch(() => {
      setTitle(found.title);
      follow(null);
    });
  };

  if (planned) batch(() => {
    following = false;
    setTitle(planned.title);
    apply(planned);
  });

  return {
    event, access, title, read, settle, allDay, repeat, pattern, chooseRepeat, reminder, setReminder, calendar, setCalendar, location, setLocation, picking, setPicking,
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
      if (reminder() !== null) setReminder(allDay() ? DEFAULT_ALL_DAY_REMINDER : DEFAULT_REMINDER);
    }),
    ready: () => (name().trim() !== "" || event?.title === name()) && calendar() !== "",
    written: () => ({
      calendarId: calendar(),
      title: typed(name(), event?.title),
      start: allDay() ? timeOn(dayAt(start()), 0) : start(),
      end: allDay() ? timeOn(dayAt(end()) + 1, 0) : end(),
      allDay: allDay(),
      repeat: repeat(),
      rule: pattern() && ruleOf(pattern()!),
      reminder: reminder(),
      location: typed(location(), event?.location) || null,
    }),
  };
}
