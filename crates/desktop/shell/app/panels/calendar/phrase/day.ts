import { addDays, addMonths, valid, weekday } from "../../../start/search/answers/calendar.ts";
import { parseDate, resolve } from "../../../start/search/answers/dates.ts";
import { dayNumber, type Day } from "../../../start/search/answers/days.ts";
import { NEXT, ORDINAL, RANGE_END, RANGE_START } from "../../../start/search/answers/vocabulary.ts";
import type { Reading } from "./reading.ts";
import { LIMIT, NEVER_DAYS, OF, ON, SHORT_WEEKDAYS, THE, WEEKDAYS, WEEKENDS } from "./vocabulary.ts";

export interface Picked {
  day: Day;
  /** Whether it's today only because today has that weekday. */
  sameWeekday?: boolean;
}

const LONG_WORD = 5;
const SATURDAY = 6;

function resolved(month: number, day: number, year: number | null, today: Day): Picked | null {
  const found = { year: year ?? today.year, month, day };
  if (year === null && dayNumber(found) < dayNumber(today)) found.year++;
  return valid(found) ? { day: found } : null;
}

export function weekdayOf(reading: Reading, short: boolean): number | null {
  const token = reading.take() ?? "";
  return WEEKDAYS.get(token) ?? (short ? SHORT_WEEKDAYS.get(token) : undefined) ?? (token.length >= LONG_WORD ? reading.words.weekdays.get(token) : undefined) ?? null;
}

function monthOf(reading: Reading): number | null {
  const token = reading.take() ?? "";
  const exact = reading.words.months.get(token);
  if (exact) return exact;
  return reading.words.monthStems.find(([name]) => name.length >= LONG_WORD && token.startsWith(name) && token.length - name.length <= 3)?.[1] ?? null;
}

function numberOf(reading: Reading): number | null {
  const found = /^(\d{1,2})\.?$/.exec(reading.take() ?? "");
  const day = Number(found?.[1]);
  return day >= 1 && day <= 31 ? day : null;
}

function yearOf(reading: Reading): number | null {
  if (!/^\d{4}$/.test(reading.peek() ?? "")) return null;
  return Number(reading.take());
}

export function readDate(reading: Reading, led: boolean): Picked | null {
  return reading.attempt(() => named(reading)) ?? reading.attempt(() => numeric(reading, led));
}

function named(reading: Reading): Picked | null {
  const dayFirst = reading.attempt(() => {
    const day = numberOf(reading);
    if (!day) return null;
    reading.word(ORDINAL);
    reading.word(OF);
    const month = monthOf(reading);
    return month ? { day, month } : null;
  });
  const found = dayFirst ?? reading.attempt(() => {
    const month = monthOf(reading);
    const day = month ? numberOf(reading) : null;
    if (!month || !day) return null;
    reading.word(ORDINAL);
    return { day, month };
  });
  return found ? resolved(found.month, found.day, yearOf(reading), reading.today) : null;
}

function numeric(reading: Reading, led: boolean): Picked | null {
  const token = reading.take() ?? "";
  const iso = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(token);
  if (iso) return resolved(Number(iso[2]), Number(iso[3]), Number(iso[1]), reading.today);
  const found = /^(\d{1,2})([./])(\d{1,2})(?:\2(\d{4}|\d{2}))?(\.?)$/.exec(token);
  if (!found) return null;
  const [, first, separator, second, year, dot] = found;
  if (separator === "." && !year && !dot && !led && token.length < 5) return null;
  const monthFirst = Number(second) > 12 || (separator === "/" && reading.words.order === "mdy" && Number(first) <= 12);
  const [day, month] = monthFirst ? [Number(second), Number(first)] : [Number(first), Number(second)];
  return resolved(month, day, year ? Number(year.length === 2 ? `20${year}` : year) : null, reading.today);
}

function upcoming(reading: Reading): Picked | null {
  if (!reading.word(NEXT)) return null;
  const { today } = reading;
  const unit = reading.words.units.get(reading.peek() ?? "");
  if (unit === "weeks" || unit === "months" || unit === "years") {
    reading.at++;
    return { day: unit === "weeks" ? addDays(today, 7) : addMonths(today, unit === "years" ? 12 : 1) };
  }
  const nextMonday = addDays(today, 7 - ((weekday(today) + 6) % 7));
  if (reading.word(WEEKENDS)) return { day: addDays(nextMonday, SATURDAY - 1) };
  const chosen = weekdayOf(reading, true);
  return chosen === null ? null : { day: addDays(nextMonday, (chosen + 6) % 7) };
}

function relative(reading: Reading): Picked | null {
  const token = reading.take() ?? "";
  if (token === "day" && reading.take() === "after" && reading.take() === "tomorrow") return { day: addDays(reading.today, 2) };
  const days = token.length < 3 || NEVER_DAYS.has(token) ? undefined : reading.words.relativeDays.get(token);
  return days === undefined || days < 0 ? null : { day: addDays(reading.today, days) };
}

function ofTheMonth(reading: Reading): Picked | null {
  const dotted = reading.peek()?.endsWith(".");
  const day = numberOf(reading);
  if (!day || !(dotted || reading.word(ORDINAL))) return null;
  for (let ahead = 0; ahead < 3; ahead++) {
    const month = addMonths({ ...reading.today, day: 1 }, ahead);
    const found = { ...month, day };
    if (valid(found) && dayNumber(found) >= dayNumber(reading.today)) return { day: found };
  }
  return null;
}

function monthAlone(reading: Reading): Picked | null {
  const month = monthOf(reading);
  return month ? resolved(month, 1, yearOf(reading), reading.today) : null;
}

function holiday(reading: Reading): Picked | null {
  const found = parseDate(reading, reading.words);
  const day = found?.kind === "day" ? resolve(found, reading.today, "future") : null;
  return day && { day };
}

function onWeekday(reading: Reading, led: boolean): Picked | null {
  const chosen = weekdayOf(reading, led);
  if (chosen === null) return null;
  const ahead = (chosen - weekday(reading.today) + 7) % 7;
  return { day: addDays(reading.today, ahead), sameWeekday: ahead === 0 };
}

function weekend(reading: Reading): Picked | null {
  return reading.word(WEEKENDS) ? { day: addDays(reading.today, (SATURDAY - weekday(reading.today) + 7) % 7) } : null;
}

export function readDay(reading: Reading): Picked | null {
  const limit = !!reading.word(LIMIT) || reading.peek() === "in" && !!reading.take();
  const led = limit || !!reading.word(ON) || !!reading.word(RANGE_START);
  const the = !!reading.word(THE);
  const attempt = (read: (current: Reading, led: boolean) => Picked | null) => reading.attempt(() => read(reading, led));
  return attempt(relative) ?? attempt(upcoming) ?? attempt(weekend) ?? attempt(readDate) ?? attempt(onWeekday)
    ?? (led || the ? attempt(ofTheMonth) : null) ?? (led ? attempt(holiday) : null) ?? (limit ? attempt(monthAlone) : null);
}

export function readEnd(reading: Reading, from: Day): Day | null {
  if (!reading.word(RANGE_END)) return null;
  const found = readDay(reading);
  return found && dayNumber(found.day) > dayNumber(from) ? found.day : null;
}
