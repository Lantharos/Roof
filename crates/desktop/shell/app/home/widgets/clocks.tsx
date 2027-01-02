import { DIAL_FACE, DIAL_SIZE, lunarPhase, MINUTE, moonGlyph, SECOND, wallClock } from "../../../../../../app/session/time.ts";
import { createMemo, tw } from "@lantharos/adler";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { profiles } from "../../panels/quick/state.ts";
import { date, time, type Widget } from "./model.ts";

export const defaultZones = "Europe/Berlin, America/New_York, Asia/Tokyo";
export function cities(text: string) {
  return text.split(",").map(city => city.trim().replaceAll(" ", "_")).filter(Boolean).slice(0, 6);
}
export function validZones(text: string) {
  try {
    const list = cities(text);
    for (const timeZone of list) new Intl.DateTimeFormat(formats(), { timeZone });
    return !!list.length;
  } catch {
    return false;
  }
}

function World({ now, zones }: { now: () => Date; zones: string[] }) {
  return <view class="flex-col w-full gap-2">
    {zones.map(zone => {
      const city = zone.split("/").at(-1)!.replaceAll("_", " ");
      return <view class="items-center gap-1 text-[13px]">
        <view class="grow truncate">{city}</view>
        <view class="font-semibold">{() => time(now(), zone)}</view>
      </view>;
    })}
  </view>;
}

function Dial({ now, seconds, size }: { now: () => Date; seconds: () => boolean; size: number }) {
  const scale = size / DIAL_SIZE;
  const hand = (angle: () => number, length: number, width: number) => {
    const reach = length + width / 2;
    const total = length + width + 4;
    return <view class="absolute" style={() => ({
      inset: [(DIAL_SIZE / 2 - reach) * scale, null, null, (DIAL_SIZE - width) / 2 * scale], width: width * scale, height: total * scale,
      radius: width / 2 * scale, round: true, background: palette.ink, origin: [0.5, reach / total], rotate: angle(), settle: "follow",
    })} />;
  };
  return <view class="relative shrink-0" style={{ width: size, height: size }}>
    <image style={{ width: size, height: size }} fit="contain" tint={palette.ink} src={DIAL_FACE} />
    {hand(() => (now().getHours() + now().getMinutes() / 60) * 30, 30, 6)}
    {hand(() => now().getMinutes() * 6, 46, 4)}
    {() => seconds() && hand(() => now().getSeconds() * 6, 54, 1.5)}
  </view>;
}

export function Clock({ current }: Widget) {
  const { builtin, options, size } = current();
  const seconds = createMemo(() => builtin === "analog" && options?.seconds !== "off" && profiles()?.active !== "power-saver");
  const now = wallClock(() => (seconds() ? SECOND : MINUTE));
  const zones = cities(options?.cities || defaultZones);
  const large = size === "large";
  if (builtin === "world") return <World now={now} zones={zones.slice(0, size === "small" || size === "wide" ? 4 : 6)} />;
  return <view class="flex-col w-full items-center justify-center gap-4">
    <view style={size === "wide" ? tw("flex items-center gap-4") : tw("flex-col items-center gap-1")}>
      {builtin === "analog"
        ? <Dial now={now} seconds={seconds} size={large ? 224 : DIAL_SIZE} />
        : <view style={{ fontSize: large ? 64 : size === "wide" ? 44 : 32, fontWeight: 600, tabular: true }}>{() => time(now())}</view>}
      {(builtin !== "analog" || size !== "small") && <view class="text-[13px] text-quiet">{() => date(now())}</view>}
    </view>
    {large && builtin === "clock" && <World zones={zones.slice(0, 3)} now={now} />}
  </view>;
}

export function Moon() {
  const now = wallClock(() => 30 * MINUTE);
  const period = 29.530588853;
  const phase = createMemo(() => lunarPhase(now()));
  const lit = () => Math.round(50 - 50 * Math.cos(2 * Math.PI * phase()));
  return <view class="flex-col items-center gap-1">
    <view class="text-4xl">{() => moonGlyph(phase())}</view>
    <view class="font-semibold">{() => t("widget-lit", { percent: lit() })}</view>
    <view class="text-xs text-quiet">{() => t(phase() < 0.5 ? "widget-full" : "widget-new", {
      days: Math.ceil(((phase() < 0.5 ? 0.5 : 1) - phase()) * period),
    })}</view>
  </view>;
}
