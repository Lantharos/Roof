import { createEffect, createSignal, every, onCleanup } from "@lantharos/adler";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import type { Control } from "../../extensions/state.ts";
import { desktop } from "../../feeds.ts";

export type Widget = { current: () => Control };
const labels: Record<string, string> = {
  clock: "widget-clock", analog: "widget-analog", world: "widget-world", sun: "widget-sun", month: "widget-month",
  agenda: "widget-agenda", countdown: "widget-countdown", weather: "widget-weather", moon: "widget-moon",
  photo: "widget-photo", stack: "widget-stack", batteries: "widget-batteries", storage: "widget-storage",
  network: "widget-network", sticky: "widget-sticky", quick: "widget-quick",
};
export const title = (control: Control) => control.builtin ? t(labels[control.builtin]!) : control.name;
export const time = (value: Date, timeZone?: string) => value.toLocaleTimeString(formats(), {
  hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour, timeZone,
});
export const date = (value: Date) => value.toLocaleDateString(formats(), { weekday: "short", day: "numeric", month: "short" });
export function clock(seconds: () => boolean = () => false) {
  const [now, set] = createSignal(new Date());
  createEffect(() => {
    onCleanup(every(seconds() ? 1000 : 60_000, () => set(new Date())));
  });
  return now;
}

export const papers = { yellow: "#f6e27a", pink: "#f5b8c8", green: "#bfe3b0", blue: "#b8d8f2" } as const;
