import { formats, t } from "../../../../../../../app/i18n/index.ts";
import { desktop } from "../../../feeds.ts";
import { dateOf, dayNumber } from "../days.ts";

export const MINUTE = 60_000;
export const HOUR = 60 * MINUTE;

const DAY_MINUTES = 24 * 60;
const HALF_DAY = DAY_MINUTES / 2;

export const dayAt = (time: number) => dayNumber(new Date(time));

export function minutesAt(time: number): number {
  const date = new Date(time);
  return date.getHours() * 60 + date.getMinutes();
}

export function timeOn(day: number, minutes: number): number {
  const date = dateOf(day);
  date.setHours(0, minutes);
  return date.getTime();
}

export function nextHour(day: number): number {
  const now = new Date();
  return timeOn(day, Math.min(now.getHours() + 1, 23) * 60);
}

export function dayText(day: number): string {
  const date = dateOf(day);
  const year = date.getFullYear() === new Date().getFullYear() ? undefined : "numeric";
  return date.toLocaleDateString(formats(), { weekday: "short", month: "short", day: "numeric", year });
}

export function whenText(start: number, allDay: boolean): string {
  const [day, today] = [dayAt(start), dayAt(Date.now())];
  return [day !== today && dayText(day), allDay ? t("calendar-all-day") : timeText(minutesAt(start))].filter(Boolean).join(" · ");
}

export function timeText(minutes: number): string {
  return new Date(2023, 0, 1, 0, minutes).toLocaleTimeString(formats(), { hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour ?? false });
}

export function readTime(text: string, from: number, ahead: boolean): number | undefined {
  const found = /^\s*(\d{1,2}?)[:.\s]?(\d{2})?\s*([ap])?(?!\d)/i.exec(text);
  if (!found) return;
  const [, hours, minutes = "0", half] = found;
  const typed = Number(hours) * 60 + Number(minutes);
  if (typed >= DAY_MINUTES || Number(minutes) > 59) return;
  if (!desktop()?.twelveHour || Number(hours) > 12) return typed;
  const morning = typed % HALF_DAY;
  const evening = morning + HALF_DAY;
  if (half) return half.toLowerCase() === "p" ? evening : morning;
  if (ahead) return morning <= from && evening > from ? evening : morning;
  return Math.abs(morning - from) < Math.abs(evening - from) ? morning : evening;
}

export const stepTime = (minutes: number, steps: number) => (Math.round(minutes / 15 + steps) * 15 + DAY_MINUTES) % DAY_MINUTES;

export const HALF_HOURS = Array.from({ length: 48 }, (_, index) => index * 30);
