import { formats } from "../../../../../../app/i18n/index.ts";
import { timeZone } from "../../../../../../app/session/time.ts";

const formatters = new Map<string, Intl.DateTimeFormat>();
const NARROW_TIME = new Set<Intl.DateTimeFormatPartTypes>(["hour", "minute"]);

function formatter(options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const locale = formats();
  const key = `${locale} ${timeZone()} ${JSON.stringify(options)}`;
  let found = formatters.get(key);
  if (!found) formatters.set(key, (found = new Intl.DateTimeFormat(locale, options)));
  return found;
}

const timeOptions = (twelveHour: boolean, seconds: boolean): Intl.DateTimeFormatOptions => ({
  hour: twelveHour ? "numeric" : "2-digit",
  minute: "2-digit",
  ...(seconds ? { second: "2-digit" } : {}),
  hourCycle: twelveHour ? "h12" : "h23",
});

export function timeText(now: Date, twelveHour: boolean, seconds: boolean): string {
  return formatter(timeOptions(twelveHour, seconds)).format(now);
}

export function dateText(now: Date, weekday: boolean): string {
  return formatter({ ...(weekday ? { weekday: "short" } : {}), day: "numeric", month: "short" }).format(now);
}

export function narrowDate(now: Date): string {
  return formatter({ day: "numeric", month: "short" }).format(now);
}

function narrowTimeLines(now: Date, twelveHour: boolean, seconds: boolean): string[] {
  const parts = formatter(timeOptions(twelveHour, seconds)).formatToParts(now);
  const time = parts.filter(
    (part, index) =>
      NARROW_TIME.has(part.type) || (part.type === "literal" && NARROW_TIME.has(parts[index - 1]!.type) && NARROW_TIME.has(parts[index + 1]?.type ?? "literal")),
  );
  const second = parts.find((part) => part.type === "second");
  const period = parts.find((part) => part.type === "dayPeriod");
  return [time.map((part) => part.value).join(""), ...(second ? [`:${second.value}`] : []), ...(period ? [period.value] : [])];
}

function narrowDateLines(now: Date, fits: boolean): string[] {
  const parts = formatter({ day: "numeric", month: "short" }).formatToParts(now);
  if (fits || !parts.some((part) => /\p{L}/u.test(part.value))) return [parts.map((part) => part.value).join("")];
  const lines: string[] = [];
  for (const part of parts) {
    if (part.type !== "literal") lines.push(part.value);
    else if (lines.length > 0) lines[lines.length - 1] += part.value.trim();
  }
  return lines;
}

export function narrowText(now: Date, twelveHour: boolean, seconds: boolean, weekday: boolean, dateFits: boolean): string {
  const date = [...(weekday ? [formatter({ weekday: "short" }).format(now)] : []), ...narrowDateLines(now, dateFits)];
  return [...narrowTimeLines(now, twelveHour, seconds), ...date].join("\n");
}
