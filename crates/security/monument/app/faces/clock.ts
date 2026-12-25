import { formats } from "../../../../../app/i18n/index.ts";

import type { Face } from "./faces.ts";

const WIDEST_HOURS = [10, 22];

export interface ClockFormat {
  twelveHour: boolean;
  seconds: boolean;
}

const hourCycle = (twelveHour: boolean) => (twelveHour ? "h12" : "h23");

export function formatTime(time: Date, { twelveHour, seconds }: ClockFormat, stacked: boolean): string {
  if (stacked) {
    const parts = new Intl.DateTimeFormat(formats(), { hour: "2-digit", minute: "2-digit", hourCycle: hourCycle(twelveHour) }).formatToParts(time);
    const part = (type: string) => parts.find((entry) => entry.type === type)!.value;
    return `${part("hour")}\n${part("minute")}`;
  }
  return new Intl.DateTimeFormat(formats(), {
    hour: "numeric",
    minute: "2-digit",
    second: seconds ? "2-digit" : undefined,
    hourCycle: hourCycle(twelveHour),
  }).format(time);
}

export const formatLongDate = (time: Date): string =>
  new Intl.DateTimeFormat(formats(), { weekday: "long", month: "long", day: "numeric" }).format(time);

export const widestTimes = (format: ClockFormat, face: Face): string[] =>
  WIDEST_HOURS.map((hour) => formatTime(new Date(2000, 0, 1, hour, 58, 58), format, face.stacked));
