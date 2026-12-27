import { formats, t } from "../../../../../../../app/i18n/index.ts";
import { WORKING_WEEK, type Pattern } from "../phrase/pattern.ts";
import type { Repeat } from "./draft.ts";
import { MINUTE, timeText } from "./when.ts";

const DAY = 1440;
const YEAR = 365 * DAY * MINUTE;

export const REPEATS: Record<Repeat, string> = {
  never: "calendar-repeat-never",
  daily: "calendar-repeat-daily",
  weekly: "calendar-repeat-weekly",
  monthly: "calendar-repeat-monthly",
  yearly: "calendar-repeat-yearly",
  custom: "calendar-repeat-custom",
};

const EVERY: Record<Pattern["unit"], string> = {
  days: "calendar-repeat-every-days",
  weeks: "calendar-repeat-every-weeks",
  months: "calendar-repeat-every-months",
  years: "calendar-repeat-every-years",
};

const weekdayText = (weekday: number, style: "short" | "long") =>
  new Date(2023, 0, 1 + weekday).toLocaleDateString(formats(), { weekday: style });

function patternText({ unit, every, weekdays, nth }: Pattern): string {
  if (nth) return t("calendar-repeat-nth", { week: nth.week < 0 ? "last" : String(nth.week), day: weekdayText(nth.weekday, "long") });
  if (!weekdays) return t(EVERY[unit], { count: every });
  if (every === 1 && weekdays.length === WORKING_WEEK.length && WORKING_WEEK.every((day) => weekdays.includes(day))) return t("calendar-repeat-working-days");
  const days = new Intl.ListFormat(formats()).format(weekdays.map((day) => weekdayText(day, weekdays.length > 1 ? "short" : "long")));
  return every === 1 ? t("calendar-repeat-on", { days }) : t("calendar-repeat-weeks-on", { count: every, days });
}

export function repeatText(repeat: Repeat, pattern: Pattern | null): string {
  if (repeat !== "custom" || !pattern) return t(REPEATS[repeat]);
  const text = patternText(pattern);
  const { until } = pattern;
  if (!until) return text;
  const last = new Date(until.year, until.month - 1, until.day);
  const year = last.getTime() - Date.now() > YEAR ? "numeric" : undefined;
  return t("calendar-repeat-until", { repeat: text, date: last.toLocaleDateString(formats(), { day: "numeric", month: "short", year }) });
}

function allDayReminderText(minutes: number): string {
  const days = Math.ceil(minutes / DAY);
  const time = timeText(days * DAY - minutes);
  return days ? t("calendar-reminder-days-at", { count: days, time }) : t("calendar-reminder-same-day", { time });
}

export function reminderText(minutes: number | null, allDay: boolean): string {
  if (minutes === null) return t("calendar-reminder-none");
  if (allDay) return allDayReminderText(minutes);
  if (minutes === 0) return t("calendar-reminder-start");
  if (minutes % DAY === 0) return t("calendar-reminder-days", { count: minutes / DAY });
  if (minutes % 60 === 0) return t("calendar-reminder-hours", { count: minutes / 60 });
  return t("calendar-reminder-minutes", { count: minutes });
}
