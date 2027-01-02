import { createEffect, every, onCleanup } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";
import { formats } from "../../../../app/i18n/index.ts";
import { batterySvg } from "../../../../app/session/battery.ts";
import { dial, lunarPhase, MINUTE, moonGlyph, wallClock } from "../../../../app/session/time.ts";
import { battery, desktop } from "./feeds.ts";

const weather = feed<{ temperature: number; condition: string; sunrise: number; sunset: number } | null>("weather");
const cities = ["Europe/Berlin", "America/New_York", "Asia/Tokyo"];
const sky: Record<string, string> = {
  clear: "☀", clouds: "☁", fog: "🌫", drizzle: "🌦", rain: "🌧", storm: "⛈", snow: "❄",
};

export function Widgets({ items }: { items: () => string[] }) {
  const now = wallClock(() => MINUTE);
  const time = (date: Date, timeZone?: string) => date.toLocaleTimeString(formats(), {
    timeZone, hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour,
  });
  createEffect(() => {
    if (!items().some(id => id === "weather" || id === "sun-arc")) return;
    const read = () => post("lock-weather", true);
    read();
    onCleanup(every(1_800_000, read));
  });

  function content(id: string) {
    switch (id) {
      case "digital-clock": return <>
        <view class="text-lg font-semibold">{time(now())}</view>
        <view class="text-xs">{now().toLocaleDateString(formats(), { weekday: "short", day: "numeric", month: "short" })}</view>
      </>;
      case "analog-clock": return <image class="size-[76px]" fit="contain" src={dial(now(), false)} />;
      case "world-clocks": return cities.map(city => <view class="flex-col items-center">
        <view class="text-[10px]">{city.split("/")[1]!.replace("_", " ")}</view>
        <view class="text-xs font-semibold">{time(now(), city)}</view>
      </view>);
      case "battery": {
        const power = battery();
        return power?.present ? <>
          <image class="w-9 h-6" fit="contain" src={batterySvg(power)} />
          <view class="text-lg font-semibold">{Math.round(power.percent)}%</view>
        </> : <view class="text-2xl">🔌</view>;
      }
      case "moon-phase": {
        const phase = lunarPhase(now());
        return <>
          <view class="text-[32px]">{moonGlyph(phase)}</view>
          <view class="text-sm">{Math.round(50 - 50 * Math.cos(phase * 2 * Math.PI))}%</view>
        </>;
      }
      case "sun-arc":
      case "weather": {
        const report = weather();
        if (!report) return <view class="text-lg">—</view>;
        return id === "weather" ? <>
          <view class="text-[28px]">{sky[report.condition]}</view>
          <view class="text-xl font-semibold">{Math.round(report.temperature)}°</view>
        </> : <>
          <view class="text-sm">↑ {time(new Date(report.sunrise))}</view>
          <view class="text-sm">↓ {time(new Date(report.sunset))}</view>
        </>;
      }
    }
  }
  return <view class="gap-3 items-center">
    {() => items().slice(0, 4).map(id =>
      <view class="size-[96px] rounded-3xl bg-[#0000004d] text-white flex-col items-center justify-center gap-1">
        {() => content(id)}
      </view>)}
  </view>;
}
