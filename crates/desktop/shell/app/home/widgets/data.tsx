import { createEffect, createMemo, createSignal, every, onCleanup } from "@lantharos/adler";
import { accent } from "../../../../../../app/accent.ts";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import { act } from "../../extensions/state.ts";
import { battery } from "../../feeds.ts";
import { ProgressBar } from "../../panels/printing/bars.tsx";
import { profiles, wifi } from "../../panels/quick/state.ts";
import { date, time, type Widget } from "./model.ts";

function bytes(count: number) {
  const units = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"];
  const i = Math.min(4, Math.floor(Math.log10(Math.max(1, count)) / 3));
  return (count / (1000 ** i)).toLocaleString(formats(), { style: "unit", unit: units[i], maximumFractionDigits: 1 });
}

interface Traffic { up: number; down: number; devices: string[] }
function Network({ current }: Widget) {
  const [history, set] = createSignal<{ down: number; up: number }[]>([]);
  let previous: Traffic | undefined;
  let last = 0;
  const traffic = () => current().data as Traffic | undefined;
  createEffect(() => {
    const value = traffic();
    if (!value || previous && previous.down === value.down && previous.up === value.up) return;
    const now = Date.now();
    const rate = (amount: number) => Math.max(0, amount) * 1000 / Math.max(1, now - last);
    const down = previous ? rate(value.down - previous.down) : 0;
    const up = previous ? rate(value.up - previous.up) : 0;
    set(series => [...series.slice(-29), { down, up }]);
    previous = value;
    last = now;
  });
  const latest = () => history().at(-1);
  return <view class="flex-col gap-1 w-full">
    <view class="text-sm font-semibold truncate">{() => wifi()?.ssid || traffic()?.devices[0] || t("widget-network")}</view>
    <view class="flex items-end gap-px h-[42px]">
      {() => {
        const peak = Math.max(1, ...history().map(row => row.down + row.up));
        return history().map(row => <view class="rounded-full grow" style={{ maxWidth: 6, height: Math.max(2, (row.down + row.up) * 42 / peak), background: accent.primary }} />);
      }}
    </view>
    <view class="text-[13px]">{() => "↓ " + t("widget-rate", { value: bytes(latest()?.down ?? 0) })}</view>
    <view class="text-[13px]">{() => "↑ " + t("widget-rate", { value: bytes(latest()?.up ?? 0) })}</view>
    {() => current().size === "large" && wifi()?.strength != null && <view class="text-sm">{() => t("widget-strength", { value: wifi()!.strength! })}</view>}
  </view>;
}

interface Weather {
  sunrise: number;
  sunset: number;
  nextSunrise: number;
  temperature: number;
  hours: { time: number; temperature: number }[];
  days: { time: number; high: number; low: number }[];
}
function WeatherView({ current }: Widget) {
  return () => {
    const { data, size, builtin } = current();
    if (data === undefined) return null;
    if (!data) return <view class="text-sm text-quiet">{t("widget-location")}</view>;
    const report = data as Weather;
    if (builtin === "sun") {
      const rise = new Date(report.sunrise);
      const set = new Date(report.sunset);
      return <view class="flex-col items-center gap-2">
        <view class="text-xl font-semibold">{"↑ " + time(rise)}</view>
        <view class="text-xl font-semibold">{"↓ " + time(set)}</view>
        <view class="text-xs text-quiet">{t("widget-daylight", { hours: Math.round((report.sunset - report.sunrise) / 360000) / 10 })}</view>
      </view>;
    }
    return <view class="flex-col items-center gap-2 w-full">
      <view class="text-[36px] font-semibold">{Math.round(report.temperature) + "°"}</view>
      {size === "wide" && <view class="gap-3">{report.hours.slice(0, 4).map(item => <view class="flex-col items-center">
        <view class="text-xs text-quiet">{time(new Date(item.time))}</view>
        <view class="text-sm">{Math.round(item.temperature) + "°"}</view>
      </view>)}</view>}
      {(size === "large" || size === "tall") && report.days.slice(0, 6).map(day =>
        <view class="flex w-full text-xs gap-2">
          <view class="grow truncate">{date(new Date(day.time))}</view>
          <view>{Math.round(day.low) + "° " + Math.round(day.high) + "°"}</view>
        </view>)}
    </view>;
  };
}

export function Data({ current }: Widget) {
  const { control, builtin, kind } = current();
  const saving = createMemo(() => profiles()?.active === "power-saver");
  createEffect(() => {
    if (kind === "catalog" || builtin === "batteries") return;
    const interval = builtin === "network" ? saving() ? 10_000 : 2_000 : builtin === "storage" ? 60_000 : 1_800_000;
    onCleanup(every(interval, () => act(control, "sample")));
  });
  if (builtin === "network") return <Network current={current} />;
  if (builtin === "weather" || builtin === "sun") return <WeatherView current={current} />;
  if (builtin === "batteries") return <view class="flex-col gap-2 w-full">
    <view class="font-semibold text-sm">{t("widget-batteries")}</view>
    {() => battery()?.present ? <>
      <view class="text-[28px] font-semibold">{Math.round(battery()!.percent) + "%"}</view>
      <ProgressBar progress={() => battery()!.percent / 100} />
      {battery()?.charging && <view class="text-xs">{t("widget-charging")}</view>}
    </> : <view class="text-sm text-quiet">{t("widget-ac")}</view>}
  </view>;
  return () => {
    const disk = current().data as { total: number; available: number } | undefined;
    if (!disk) return null;
    return <view class="flex-col gap-2 w-full">
      <view class="text-sm font-semibold">{t("widget-storage")}</view>
      <view class="text-[23px] font-semibold">{bytes(disk.available)}</view>
      <ProgressBar progress={() => 1 - disk.available / disk.total} />
      <view class="text-xs text-quiet">{t("widget-available", { total: bytes(disk.total) })}</view>
    </view>;
  };
}
