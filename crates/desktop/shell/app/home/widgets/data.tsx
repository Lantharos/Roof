import { createEffect, createMemo, createSignal, every, onCleanup } from "@lantharos/adler";
import { accent } from "../../../../../../app/accent.ts";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import { act } from "../../extensions/state.ts";
import { battery } from "../../feeds.ts";
import { ProgressBar } from "../../panels/printing/bars.tsx";
import { profiles, wifi } from "../../panels/quick/state.ts";
import { date, time, widgetsActive, type Widget } from "./model.ts";

function bytes(count: number) {
  const units = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"];
  const i = Math.min(4, Math.floor(Math.log10(Math.max(1, count)) / 3));
  return (count / (1000 ** i)).toLocaleString(formats(), { style: "unit", unit: units[i], maximumFractionDigits: 1 });
}

interface Traffic {
  up: number;
  down: number;
  at: number;
  device: string;
  name?: string;
  speed?: number;
  address?: string;
  wireless?: boolean;
  today: number;
}

function Network({ current }: Widget) {
  const [history, set] = createSignal<{ down: number; up: number }[]>([]);
  let previous: Traffic | undefined;
  const traffic = () => current().data as Traffic | undefined;
  createEffect(() => {
    const value = traffic();
    if (!value || previous?.at === value.at) return;
    const delta = previous && previous.device === value.device ? value.at - previous.at : 0;
    const rate = (amount: number) => delta > 0 ? Math.max(0, amount) * 1000 / delta : 0;
    const down = previous ? rate(value.down - previous.down) : 0;
    const up = previous ? rate(value.up - previous.up) : 0;
    set(series => [...(delta > 0 ? series.slice(-29) : []), { down, up }]);
    previous = value;
  });
  const latest = () => history().at(-1);
  const { size } = current();
  return <view class="w-full gap-4" style={size === "wide" ? { align: "center" } : { direction: "column" }}>
    <view class="flex-col gap-1 grow">
      <view class="text-sm font-semibold truncate">{() => traffic()?.name || traffic()?.device || t("widget-network")}</view>
      <view class="flex items-end gap-px" style={{ height: size === "large" ? 90 : 42 }}>
        {() => {
          const peak = Math.max(1, ...history().map(row => row.down + row.up));
          return history().map(row => <view class="rounded-full grow" style={{ maxWidth: 6, height: Math.max(2, (row.down + row.up) * (size === "large" ? 90 : 42) / peak), background: accent.primary }} />);
        }}
      </view>
      <view class="text-[13px]">{() => "↓ " + t("widget-rate", { value: bytes(latest()?.down ?? 0) })}</view>
      <view class="text-[13px]">{() => "↑ " + t("widget-rate", { value: bytes(latest()?.up ?? 0) })}</view>
    </view>
    {size !== "small" && <view class="flex-col gap-1.5 grow">
      {() => {
        const info = traffic();
        if (!info?.device) return null;
        return <>
          <view class="text-sm">{t("widget-today", { value: bytes(info.today) })}</view>
          {info.speed ? <view class="text-sm">{t("widget-speed", { speed: Math.round(info.speed) })}</view> : null}
          {info.address && <view class="text-sm text-quiet">{info.address}</view>}
          {info.wireless && wifi()?.strength != null && <view class="text-sm">{t("widget-strength", { value: wifi()!.strength! })}</view>}
        </>;
      }}
    </view>}
  </view>;
}

interface Volume { name: string; total: number; available: number }
interface Disk extends Volume { drives?: Volume[]; categories?: Record<string, number> }
const categories: Record<string, [string, string]> = {
  apps: ["widget-storage-apps", "#6d99e8"], documents: ["widget-storage-documents", "#56acb7"], pictures: ["widget-storage-pictures", "#68ab78"], music: ["widget-storage-music", "#d49158"],
  videos: ["widget-storage-videos", "#b583cb"], downloads: ["widget-storage-downloads", "#d97881"], other: ["widget-storage-other", "#9296a2"],
};

function Storage({ current }: Widget) {
  return () => {
    const disk = current().data as Disk | undefined;
    if (!disk) return null;
    const { size } = current();
    const groups = { ...disk.categories, other: Math.max(0, disk.total - disk.available -
      Object.values(disk.categories ?? {}).reduce((sum, bytes) => sum + bytes, 0)) };
    const list = Object.entries(groups).filter(([, value]) => value > 0)
      .map(([kind, value]) => ({ key: categories[kind]![0], color: categories[kind]![1], value }))
      .sort((a, b) => b.value - a.value);
    const drives = disk.drives?.slice(0, 3);
    return <view class="w-full gap-4" style={size === "large" ? { direction: "column" } : { align: "center" }}>
      <view class="flex-col grow gap-2">
        <view class="text-sm font-semibold">{t("widget-storage")}</view>
        <view class="text-[23px] font-semibold">{bytes(disk.available)}</view>
        <view class="flex w-full h-1.5 rounded-full bg-fill-12 overflow-hidden">
          {list.map(item => <view style={{ background: item.color, width: `${100 * item.value / disk.total}%`, height: "100%" }} />)}
        </view>
        <view class="text-xs text-quiet">{t("widget-available", { total: bytes(disk.total) })}</view>
      </view>
      {size !== "small" && disk.categories && <view class="flex-col grow gap-2">
        {list.slice(0, size === "large" ? 7 : 4).map(item => <view class="flex items-center text-xs gap-1.5">
          <view class="w-2 h-2 rounded-full" style={{ background: item.color }} />
          <view class="grow truncate">{t(item.key)}</view>
          <view>{bytes(item.value)}</view>
        </view>)}
      </view>}
      {drives?.length ? <view class="flex-col grow gap-2">
        {drives.map(drive => <view class="flex-col gap-1">
          <view class="flex text-xs gap-2">
            <view class="grow truncate">{drive.name}</view>
            <view>{bytes(drive.available)}</view>
          </view>
          <ProgressBar progress={() => 1 - drive.available / drive.total} />
        </view>)}
      </view> : null}
    </view>;
  };
}

function Batteries({ current }: Widget) {
  return () => {
    const { size } = current();
    const power = battery();
    const rows = (power?.peripherals ?? []).map(item => ({
      name: item.name.trim() || t("battery-device-other"), percent: item.percent, charging: item.state === 1,
    }));
    if (power?.present) rows.unshift({ name: t("widget-computer"), percent: power.percent, charging: power.charging });
    return <view class="flex-col gap-2 w-full">
      <view class="font-semibold text-sm">{t("widget-batteries")}</view>
      {rows.length ? rows.slice(0, size === "large" || size === "tall" ? 7 : 3).map(row =>
        <view class="flex-col gap-1">
          <view class="flex text-xs gap-1">
            <view class="grow truncate">{row.name}</view>
            {row.charging && (size === "wide" || size === "large") && <view class="text-quiet">{t("widget-charging")}</view>}
            <view>{Math.round(row.percent) + "%"}</view>
          </view>
          <ProgressBar progress={() => row.percent / 100} />
        </view>) : <view class="text-sm text-quiet">{t("widget-ac")}</view>}
    </view>;
  };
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
    if (kind === "catalog" || builtin === "batteries" || !widgetsActive()) return;
    const interval = builtin === "network" ? saving() ? 10_000 : 2_000 : builtin === "storage" ? 60_000 : 1_800_000;
    onCleanup(every(interval, () => act(control, "sample")));
  });
  if (builtin === "network") return <Network current={current} />;
  if (builtin === "weather" || builtin === "sun") return <WeatherView current={current} />;
  if (builtin === "batteries") return <Batteries current={current} />;
  return <Storage current={current} />;
}
