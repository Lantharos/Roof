import { addDays } from "../../../start/search/answers/calendar.ts";
import { lexicon } from "../../../start/search/answers/dates.ts";
import { dayNumber, dayOf, type Day } from "../../../start/search/answers/days.ts";
import { fold, TOKEN } from "../../../start/search/answers/text.ts";
import type { Repeat } from "../event/draft.ts";
import { readDay, readEnd, type Picked } from "./day.ts";
import { Reading } from "./reading.ts";
import { firstFrom, repeatOf, type Pattern } from "./pattern.ts";
import { DAY_MINUTES, readBefore, readClock, readLength, readOffset, readPart, type Clock } from "./time.ts";
import { readRepeat, readUntil } from "./repeats.ts";
import { BIRTHDAYS, DANGLING, PLAN, REMIND, TASK } from "./vocabulary.ts";

const MINUTE = 60_000;
const MORNING = 9 * 60;
const HOUR_MINUTES = 60;
const HALF_DAY = DAY_MINUTES / 2;
const EARLIEST = 7 * 60;
const ON_THE_DAY = -MORNING;
const BEFORE_EVENT = 10;

export interface Planned {
  title: string;
  asked: boolean;
  reminds: boolean;
  when: { start: number; end: number; allDay: boolean } | null;
  repeat: Repeat;
  /** How a custom repeat does. */
  pattern: Pattern | null;
  reminder: number;
}

interface Found {
  asked: boolean;
  reminds: boolean;
  day: Picked | null;
  end: Day | null;
  clock: Clock | null;
  part: number | null;
  at: number | null;
  length: number | null;
  repeat: Pattern | null;
  before: number | null;
}

const RULES: ((reading: Reading, found: Found) => boolean)[] = [
  (reading, found) => {
    if (found.asked) return false;
    const starts = (phrase: string[]) => phrase.every((word, index) => reading.peek(index) === word);
    const lead = REMIND.find(starts) ?? (reading.at === 0 ? PLAN.find(starts) : undefined);
    if (!lead) return false;
    reading.at += lead.length;
    found.asked = true;
    found.reminds = REMIND.includes(lead);
    return true;
  },
  (reading, found) => take(found, "before", reading, readBefore),
  (reading, found) => take(found, "repeat", reading, readRepeat),
  (reading, { repeat }) => {
    if (!repeat || repeat.until) return false;
    const until = reading.attempt(() => readUntil(reading));
    if (until) repeat.until = until;
    return !!until;
  },
  (reading, found) => {
    if (found.at !== null || found.day) return false;
    const offset = reading.attempt(() => readOffset(reading));
    if (!offset) return false;
    if ("at" in offset) found.at = offset.at;
    else found.day = { day: offset.day };
    return true;
  },
  (reading, found) => take(found, "length", reading, readLength),
  (reading, found) => take(found, "clock", reading, readClock),
  (reading, found) => take(found, "part", reading, readPart),
  (reading, found) => take(found, "day", reading, readDay),
  (reading, found) => !!found.day && take(found, "end", reading, () => readEnd(reading, found.day!.day)),
];

function take<Key extends keyof Found>(found: Found, key: Key, reading: Reading, read: (reading: Reading) => Found[Key] | null): boolean {
  if (found[key] !== null) return false;
  const value = reading.attempt(() => read(reading));
  if (value === null) return false;
  found[key] = value;
  return true;
}

function titleOf(text: string, spans: { start: number; end: number; used: boolean }[], folded: string[], reminds: boolean): string {
  const kept: { from: number; to: number }[] = [];
  for (let index = 0; index < spans.length; index++) {
    if (spans[index]!.used) continue;
    const last = kept.at(-1);
    if (last && last.to === index - 1) last.to = index;
    else kept.push({ from: index, to: index });
  }
  const clean = kept.flatMap(({ from, to }) => {
    let [first, last] = [from, to];
    if (reminds && from === kept[0]!.from) while (first <= last && TASK.has(folded[first]!)) first++;
    if (to < spans.length - 1 || from > 0) {
      while (last >= first && DANGLING.has(folded[last]!)) last--;
      while (from > 0 && first <= last && DANGLING.has(folded[first]!)) first++;
    }
    if (first > last) return [];
    const start = first === 0 ? 0 : first === from ? spans[first - 1]!.end : spans[first]!.start;
    const end = last === spans.length - 1 ? text.length : last === to ? spans[last + 1]!.start : spans[last]!.end;
    return [text.slice(start, end).replace(/^[\s,;:–—-]+|[\s,;:–—-]+$/g, "")];
  });
  const title = clean.filter(Boolean).join(" ").replace(/\s+/g, " ");
  return title.charAt(0).toLocaleUpperCase() + title.slice(1);
}

const minutesOf = (time: number) => {
  const date = new Date(time);
  return date.getHours() * 60 + date.getMinutes();
};

const instant = ({ year, month, day }: Day, minutes: number) => new Date(year, month - 1, day, 0, minutes).getTime();

function clockOf({ clock, part }: Found): Clock | null {
  if (part === null) return clock;
  if (!clock) return { start: part * 60 };
  const hour = clock.loose ?? clock.start;
  return { start: part >= 12 && hour < HALF_DAY ? hour + HALF_DAY : hour, length: clock.length };
}

function startOf({ day, repeat }: Found, clock: Clock | null, today: Day, now: number): { day: Day; minutes: number | null } | null {
  const current = minutesOf(now);
  const minutes = clock?.start ?? null;
  const passed = minutes !== null && minutes <= current;
  if (day && repeat) return { day: firstFrom(repeat, day.day), minutes };
  if (day) return { day: day.sameWeekday && (minutes === null || passed) ? addDays(day.day, 7) : day.day, minutes };
  if (repeat) return { day: firstFrom(repeat, passed ? addDays(today, 1) : today), minutes };
  if (!clock) return null;
  const soon = clock.loose
    ? [clock.loose, clock.loose + HALF_DAY].find((time) => time > current && time >= EARLIEST && time < DAY_MINUTES)
    : passed ? undefined : clock.start;
  return soon === undefined ? { day: addDays(today, 1), minutes: clock.start } : { day: today, minutes: soon };
}

function whenOf(found: Found, today: Day, now: number): Planned["when"] {
  const { at, end, length, reminds } = found;
  const clock = clockOf(found);
  const usual = reminds ? 0 : HOUR_MINUTES;
  if (at !== null) return { start: at, end: at + (length ?? usual) * MINUTE, allDay: false };
  const from = startOf(found, clock, today, now);
  if (!from) return null;
  const { day } = from;
  const days = end ? dayNumber(end) - dayNumber(day) + 1 : length && length % DAY_MINUTES === 0 ? length / DAY_MINUTES : null;
  if (from.minutes === null && (!reminds || days)) return { start: instant(day, 0), end: instant(addDays(day, days ?? 1), 0), allDay: true };
  const minutes = from.minutes ?? MORNING;
  const span = clock?.length ?? length ?? usual;
  return { start: instant(day, minutes), end: instant(end ?? day, minutes + span), allDay: false };
}

export function plan(text: string, now: number, locale: string): Planned {
  const spans = [...text.replace(/\b([ap])\.m\.?/gi, (whole, half: string) => (half + "m").padEnd(whole.length)).replace(/[’‘]/g, "'").matchAll(TOKEN)]
    .map((match) => ({ start: match.index, end: match.index + match[0].length, word: match[0], used: false }));
  const folded = spans.map(({ word }) => fold(word));
  const today = dayOf(new Date(now));
  const reading = new Reading(folded, lexicon(locale), today, now);
  const found: Found = { asked: false, reminds: false, day: null, end: null, clock: null, part: null, at: null, length: null, repeat: null, before: null };
  while (!reading.done) {
    const start = reading.at;
    if (RULES.some((rule) => rule(reading, found))) for (let index = start; index < reading.at; index++) spans[index]!.used = true;
    else reading.at++;
  }
  const title = titleOf(text, spans, folded, found.reminds);
  if (found.day && !found.repeat && folded.some((word, index) => !spans[index]!.used && BIRTHDAYS.has(word))) found.repeat = { unit: "years", every: 1 };
  const when = whenOf(found, today, now);
  const usual = when?.allDay ? ON_THE_DAY : found.reminds ? 0 : BEFORE_EVENT;
  const before = found.before !== null && when?.allDay && found.before % DAY_MINUTES === 0 ? found.before - MORNING : found.before;
  const repeat = found.repeat && when ? repeatOf(found.repeat) : "never";
  return { title, asked: found.asked, reminds: found.reminds, when, repeat, pattern: repeat === "custom" ? found.repeat : null, reminder: before ?? usual };
}
