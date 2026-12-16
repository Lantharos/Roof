import { formats } from "../../../../../../app/i18n/index.ts";

const DAY_MS = 86_400_000;
const EPOCH_WEEKDAY = 4;

export const dayNumber = (date: Date) => Math.floor(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / DAY_MS);

export function dateOf(number: number): Date {
  const date = new Date(number * DAY_MS);
  return new Date(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate());
}

export const monthIndex = (date: Date) => date.getFullYear() * 12 + date.getMonth();

export const firstOfMonth = (month: number) => new Date(Math.floor(month / 12), month % 12, 1);

export function isoWeek(date: Date): number {
  const thursday = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate() + 3 - ((date.getDay() + 6) % 7)));
  return 1 + Math.floor((thursday.getTime() - Date.UTC(thursday.getUTCFullYear(), 0, 1)) / DAY_MS / 7);
}

export function localWeekStart(): number {
  const locale = new Intl.Locale(formats()) as Intl.Locale & {
    getWeekInfo?: () => { firstDay: number };
    weekInfo?: { firstDay: number };
  };
  const firstDay = (locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 1;
  return firstDay % 7;
}

export class Weeks {
  private readonly shift: number;

  constructor(weekStart: number) {
    this.shift = (weekStart - EPOCH_WEEKDAY + 7) % 7;
  }

  firstDay(week: number): number {
    return week * 7 + this.shift;
  }

  weekOf(day: number): number {
    return Math.floor((day - this.shift) / 7);
  }

  startOf(month: number): number {
    return this.weekOf(dayNumber(firstOfMonth(month)));
  }

  monthAt(week: number): number {
    const inTopRow = monthIndex(dateOf(this.firstDay(week) + 6));
    return [inTopRow - 1, inTopRow, inTopRow + 1].reduce((best, month) =>
      Math.abs(this.startOf(month) - week) < Math.abs(this.startOf(best) - week) ? month : best,
    );
  }
}
