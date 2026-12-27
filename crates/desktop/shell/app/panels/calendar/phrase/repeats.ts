import { count } from "../../../start/search/answers/text.ts";
import { AND, NUMBER_WORDS, ORDINAL, type SpanUnit } from "../../../start/search/answers/vocabulary.ts";
import type { Day } from "../../../start/search/answers/days.ts";
import { readDate, readDay, weekdayOf } from "./day.ts";
import type { Reading } from "./reading.ts";
import { WORKING_WEEK, type Pattern } from "./pattern.ts";
import { ADVERBS, EACH_WEEKDAY, EVERY, OF, ON, ON_WORKING_DAYS, ORDER, OTHER, THE, UNTIL, WEEKENDS, WORKING_DAYS } from "./vocabulary.ts";

const WEEKEND = [6, 0];

function unitOf(reading: Reading): SpanUnit | null {
  const unit = reading.words.units.get(reading.take() ?? "");
  return unit && unit !== "hours" && unit !== "minutes" ? unit : null;
}

function dateOf(reading: Reading): number | null {
  reading.word(ON);
  reading.word(THE);
  const written = /^(\d{1,2})(\.?)$/.exec(reading.take() ?? "");
  const date = Number(written?.[1]);
  return written && date >= 1 && date <= 31 && (reading.word(ORDINAL) || written[2]) ? date : null;
}

function ofMonth(reading: Reading, every: boolean): true | null {
  if (!reading.word(OF)) return null;
  const said = reading.word(EVERY) ?? (every ? reading.word(THE) : null);
  return said !== null && unitOf(reading) === "months" ? true : null;
}

function byUnit(reading: Reading, unit: SpanUnit | null, every: number): Pattern | null {
  if (!unit) return null;
  const date = unit === "months" ? reading.attempt(() => dateOf(reading)) : null;
  return { unit, every, ...(date ? { date } : {}) };
}

function nth(reading: Reading, every: boolean): Pattern | null {
  reading.word(ON);
  reading.word(THE);
  const written = ORDER.get(reading.peek() ?? "");
  if (written !== undefined) reading.at++;
  const week = written ?? reading.attempt(() => {
    const place = Number(reading.take());
    return place >= 1 && place <= 4 && reading.word(ORDINAL) ? place : null;
  });
  const weekday = week && weekdayOf(reading, true);
  if (!week || weekday === null) return null;
  return reading.attempt(() => ofMonth(reading, every)) || every ? { unit: "months", every: 1, nth: { week, weekday } } : null;
}

function monthly(reading: Reading, every: boolean): Pattern | null {
  const date = dateOf(reading);
  if (!date) return null;
  return reading.attempt(() => ofMonth(reading, every)) || every ? { unit: "months", every: 1, date } : null;
}

function listed(reading: Reading, first: number, next: () => number | null): Pattern {
  const weekdays = [first];
  for (;;) {
    const more = reading.attempt(() => {
      reading.word(AND);
      return next();
    });
    if (more === null) return { unit: "weeks", every: 1, weekdays };
    if (!weekdays.includes(more)) weekdays.push(more);
  }
}

function afterEvery(reading: Reading): Pattern | null {
  const other = !!reading.word(OTHER);
  const amount = other ? 2 : reading.attempt(() => count(reading.take(), NUMBER_WORDS));
  const unit = reading.attempt(() => unitOf(reading));
  if (unit) return byUnit(reading, unit, amount ?? 1);
  if (other) {
    const day = weekdayOf(reading, true);
    return day === null ? null : { unit: "weeks", every: 2, weekdays: [day] };
  }
  if (amount !== null) return null;
  if (reading.word(WORKING_DAYS)) return { unit: "weeks", every: 1, weekdays: WORKING_WEEK };
  if (reading.word(WEEKENDS)) return { unit: "weeks", every: 1, weekdays: WEEKEND };
  const weekday = () => weekdayOf(reading, true);
  const first = reading.attempt(weekday);
  return first === null ? null : listed(reading, first, weekday);
}

function eachWeekday(reading: Reading): Pattern | null {
  const plural = () => (EACH_WEEKDAY.has(reading.peek() ?? "") ? weekdayOf(reading, false) : null);
  reading.word(ON);
  const first = plural();
  return first === null ? null : listed(reading, first, plural);
}

function plurals(reading: Reading): Pattern | null {
  reading.word(ON);
  if (reading.word(ON_WORKING_DAYS)) return { unit: "weeks", every: 1, weekdays: WORKING_WEEK };
  return reading.take() === "weekends" ? { unit: "weeks", every: 1, weekdays: WEEKEND } : null;
}

export function readRepeat(reading: Reading): Pattern | null {
  if (!reading.word(EVERY)) {
    const adverb = ADVERBS.get(reading.peek() ?? "");
    if (adverb) {
      reading.at++;
      return byUnit(reading, adverb, 1);
    }
    return reading.attempt(() => nth(reading, false)) ?? reading.attempt(() => monthly(reading, false)) ?? reading.attempt(() => eachWeekday(reading))
      ?? reading.attempt(() => plurals(reading));
  }
  const start = reading.at;
  if (readDate(reading, true)) {
    reading.at = start;
    return { unit: "years", every: 1 };
  }
  reading.at = start;
  return reading.attempt(() => nth(reading, true)) ?? reading.attempt(() => monthly(reading, true)) ?? reading.attempt(() => afterEvery(reading));
}

export function readUntil(reading: Reading): Day | null {
  return reading.word(UNTIL) ? readDay(reading)?.day ?? null : null;
}
