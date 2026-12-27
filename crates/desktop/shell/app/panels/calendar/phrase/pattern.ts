import { addDays, addMonths, valid, weekday } from "../../../start/search/answers/calendar.ts";
import { dayNumber, type Day } from "../../../start/search/answers/days.ts";
import type { SpanUnit } from "../../../start/search/answers/vocabulary.ts";
import type { Repeat } from "../event/draft.ts";

export interface Pattern {
  unit: SpanUnit;
  every: number;
  weekdays?: number[];
  nth?: { week: number; weekday: number };
  date?: number;
  until?: Day;
}

const NAMED: Record<SpanUnit, Repeat> = { days: "daily", weeks: "weekly", months: "monthly", years: "yearly" };
const FREQUENCY: Record<SpanUnit, string> = { days: "DAILY", weeks: "WEEKLY", months: "MONTHLY", years: "YEARLY" };
const CODES = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];

export const WORKING_WEEK = [1, 2, 3, 4, 5];

export function repeatOf({ unit, every, weekdays, nth, until }: Pattern): Repeat {
  return every === 1 && !nth && !until && (weekdays?.length ?? 1) === 1 ? NAMED[unit] : "custom";
}

export function ruleOf({ unit, every, weekdays, nth, until }: Pattern): string {
  const parts = [`FREQ=${FREQUENCY[unit]}`];
  if (every > 1) parts.push(`INTERVAL=${every}`);
  if (nth) parts.push(`BYDAY=${nth.week}${CODES[nth.weekday]}`);
  else if (weekdays) parts.push(`BYDAY=${weekdays.map((day) => CODES[day]).join(",")}`);
  if (until) parts.push(`UNTIL=${until.year}${[until.month, until.day].map((part) => String(part).padStart(2, "0")).join("")}`);
  return parts.join(";");
}

function nthIn({ year, month }: Day, { week, weekday: wanted }: { week: number; weekday: number }): Day {
  if (week > 0) {
    const first = { year, month, day: 1 };
    return addDays(first, ((wanted - weekday(first) + 7) % 7) + (week - 1) * 7);
  }
  const last = addDays(addMonths({ year, month, day: 1 }, 1), -1);
  return addDays(last, -((weekday(last) - wanted + 7) % 7));
}

export function firstFrom({ weekdays, nth, date }: Pattern, from: Day): Day {
  if (weekdays) {
    let day = from;
    while (!weekdays.includes(weekday(day))) day = addDays(day, 1);
    return day;
  }
  if (!nth && !date) return from;
  for (let ahead = 0; ; ahead++) {
    const month = addMonths({ ...from, day: 1 }, ahead);
    const day = nth ? nthIn(month, nth) : { ...month, day: date! };
    if (valid(day) && dayNumber(day) >= dayNumber(from)) return day;
  }
}
