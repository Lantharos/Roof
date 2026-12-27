import { addDays, addMonths } from "../../../start/search/answers/calendar.ts";
import type { Day } from "../../../start/search/answers/days.ts";
import { count } from "../../../start/search/answers/text.ts";
import { AM, NUMBER_WORDS, PM, RANGE_END, RANGE_START, WITHIN, type Unit } from "../../../start/search/answers/vocabulary.ts";
import { parseClock } from "../../../start/search/answers/zones.ts";
import { readDay } from "./day.ts";
import type { Reading } from "./reading.ts";
import { AT, BEFORE_IT, DAY_PARTS, FOR, HALF, HOUR_NAMES, ON, THE } from "./vocabulary.ts";

export const DAY_MINUTES = 24 * 60;
const HALF_DAY = DAY_MINUTES / 2;
const MINUTE = 60_000;
const MINUTES: Partial<Record<Unit, number>> = { minutes: 1, hours: 60, days: DAY_MINUTES, weeks: 7 * DAY_MINUTES };
const LAST_AFTERNOON_HOUR = 7;

export interface Clock {
  start: number;
  /** The hour as typed when it could be either half of the day. */
  loose?: number;
  length?: number;
}

interface Hour {
  minutes: number;
  loose: boolean;
}

function counted(reading: Reading): { amount: number; unit: Unit } | null {
  const amount = count(reading.take(), NUMBER_WORDS);
  if (amount === null) return null;
  if (reading.word(HALF)) return reading.words.units.get(reading.take() ?? "") === "hours" ? { amount: 30, unit: "minutes" } : null;
  const unit = reading.words.units.get(reading.take() ?? "");
  return unit ? { amount, unit } : null;
}

function amountOf(reading: Reading): { amount: number; unit: Unit } | null {
  if (!reading.word(HALF)) return counted(reading);
  reading.word(NUMBER_WORDS);
  return reading.words.units.get(reading.take() ?? "") === "hours" ? { amount: 30, unit: "minutes" } : null;
}

export function readOffset(reading: Reading): { at: number } | { day: Day } | null {
  if (!reading.word(WITHIN)) return null;
  const found = amountOf(reading);
  if (!found) return null;
  const { amount, unit } = found;
  if (unit === "minutes" || unit === "hours") return { at: Math.round((reading.now + amount * MINUTES[unit]! * MINUTE) / MINUTE) * MINUTE };
  if (unit === "days" || unit === "weeks") return { day: addDays(reading.today, Math.round(amount * (unit === "weeks" ? 7 : 1))) };
  return Number.isInteger(amount) ? { day: addMonths(reading.today, amount * (unit === "years" ? 12 : 1)) } : null;
}

export function readLength(reading: Reading): number | null {
  if (!reading.word(FOR)) return null;
  const found = amountOf(reading);
  const minutes = found && MINUTES[found.unit];
  return minutes ? Math.round(found.amount * minutes) : null;
}

export function readBefore(reading: Reading): number | null {
  const found = counted(reading);
  const minutes = found && MINUTES[found.unit];
  if (!minutes) return null;
  const advance = reading.peek() === "in" && reading.peek(1) === "advance";
  if (advance) reading.at += 2;
  else if (!reading.word(BEFORE_IT) || reading.attempt(readDay)) return null;
  return Math.round(found.amount * minutes);
}

export function readPart(reading: Reading): number | null {
  if (reading.word(ON) || reading.word(AT) || reading.word(WITHIN)) reading.word(THE);
  return DAY_PARTS.get(reading.take() ?? "") ?? null;
}

function hour(reading: Reading, bare: boolean): Hour | null {
  const exact = reading.attempt(parseClock);
  if (exact) return { minutes: exact.hour * 60 + exact.minute, loose: false };
  const token = reading.peek() ?? "";
  const dotted = /^(\d{1,2})\.(\d{2})$/.exec(token);
  const half = AM.has(reading.peek(1) ?? "") ? 0 : PM.has(reading.peek(1) ?? "") ? HALF_DAY : null;
  if (dotted && (bare || half !== null) && Number(dotted[1]) < 24 && Number(dotted[2]) < 60) {
    reading.at += half === null ? 1 : 2;
    const written = Number(dotted[1]) * 60 + Number(dotted[2]);
    return { minutes: half === null ? written : (written % HALF_DAY) + half, loose: false };
  }
  if (!bare || !/^\d{1,2}$/.test(token) || Number(token) > 24) return null;
  reading.at++;
  const written = Number(token) % 24;
  return { minutes: written * 60, loose: written > 0 && written <= 12 };
}

const afternoon = ({ minutes, loose }: Hour) => (loose && minutes <= LAST_AFTERNOON_HOUR * 60 ? minutes + HALF_DAY : minutes);

function between(start: Hour, end: Hour): Clock {
  let from = afternoon(start);
  if (start.loose && !end.loose) from = [start.minutes + HALF_DAY, start.minutes].find((minutes) => minutes < end.minutes) ?? start.minutes;
  const to = [end.minutes, ...(end.loose ? [end.minutes + HALF_DAY] : []), end.minutes + DAY_MINUTES].find((minutes) => minutes > from)!;
  return { start: from, length: to - from };
}

function joined(reading: Reading, at: boolean): Clock | null {
  const found = /^(\d{1,2})(?:[:.](\d{2}))?-(\d{1,2})(?:[:.](\d{2}))?$/.exec(reading.peek() ?? "");
  if (!found) return null;
  reading.at++;
  const [, first, minutes, last, more] = found;
  const half = reading.word(AM) ? 0 : reading.word(PM) ? HALF_DAY : null;
  if (Number(first) > 24 || Number(last) > 24 || (!at && half === null && !minutes && !more)) return null;
  const end = Number(last) * 60 + Number(more ?? 0);
  return between(
    { minutes: Number(first) * 60 + Number(minutes ?? 0), loose: Number(first) <= 12 && !minutes },
    { minutes: half === null ? end : (end % HALF_DAY) + half, loose: half === null && Number(last) <= 12 && !more },
  );
}

function startsDay(reading: Reading): boolean {
  const start = reading.at;
  const day = readDay(reading);
  reading.at = start;
  return !!day;
}

export function readClock(reading: Reading): Clock | null {
  const from = !!reading.word(RANGE_START);
  const strict = reading.peek() === "at" || reading.peek() === "um";
  if (!strict && startsDay(reading)) return null;
  const at = !!reading.word(AT);
  if (at) reading.word(HOUR_NAMES);
  const range = reading.attempt(() => joined(reading, at || from));
  if (range) return range;
  const start = hour(reading, at || from);
  if (!start) return null;
  const end = reading.attempt(() => (reading.word(RANGE_END) && !startsDay(reading) ? hour(reading, true) : null));
  if (end) return between(start, end);
  if (from && !at) return null;
  return { start: afternoon(start), ...(start.loose ? { loose: start.minutes } : {}) };
}
