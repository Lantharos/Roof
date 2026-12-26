import { createMemo, createSignal } from "@lantharos/adler";
import { accent } from "../../../../../../app/look/accent.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { calendars, events } from "../../panels/calendar/events.ts";
import { date, papers, time } from "./model.ts";

interface Options {
  values: () => Record<string, string>;
  update: (key: string, value: string) => void;
}

export function Papers({ values, update }: Options) {
  return <view class="gap-3 items-center">
    {Object.entries(papers).map(([name, color]) =>
      <view class="size-7 rounded-full" onClick={() => update("paper", name)} style={() => ({
        background: color, borderWidth: (values().paper ?? "yellow") === name ? 2 : 0, borderColor: palette.ink,
      })} />)}
  </view>;
}

export function Calendars({ values, update }: Options) {
  const selected = createMemo<string[]>(() => JSON.parse(values().calendars ?? "[]"));
  function toggle(id: string) {
    const next = id ? selected().includes(id) ? selected().filter(item => item !== id) : [...selected(), id] : [];
    update("calendars", JSON.stringify(next));
  }
  return <view class="flex-col gap-1">
    {() => [{ id: "", title: t("widget-all-calendars"), color: "" }, ...calendars()].map(calendar =>
      <view class="h-9 rounded-xl items-center gap-2 px-2 hover:bg-fill-12" onClick={() => toggle(calendar.id)}>
        {calendar.color && <view class="size-3 rounded-full" style={{ background: calendar.color }} />}
        <view class="grow text-sm truncate">{calendar.title || t("widget-personal")}</view>
        {() => (calendar.id ? selected().includes(calendar.id) : !selected().length) && <view class="text-sm">✓</view>}
      </view>)}
  </view>;
}

const pad = (n: number) => String(n).padStart(2, "0");

export function Moments({ values, update }: Options) {
  const [first, scroll] = createSignal(0);
  const list = createMemo(() => events().filter(event => event.start > Date.now()).slice(0, 200));
  const adjust = (by: number) => scroll(Math.max(0, Math.min(list().length - 5, first() + by)));
  return <view class="flex-col gap-1">
    {() => !list().length && <view class="text-sm text-quiet">{t("widget-no-events")}</view>}
    {() => first() > 0 && <view class="text-center rounded-lg hover:bg-fill-12" onClick={() => adjust(-5)}>⌃</view>}
    {() => list().slice(first(), first() + 5).map(event => {
      const start = new Date(event.start);
      function select() {
        update("event", event.id);
        update("eventName", event.title);
        update("date", [start.getFullYear(), pad(start.getMonth() + 1), pad(start.getDate())].join("-"));
        update("time", pad(start.getHours()) + ":" + pad(start.getMinutes()));
      }
      return <view class="flex-col p-2 rounded-xl hover:bg-fill-12" style={() => ({
        background: event.id === values().event ? accent.button : undefined,
        color: event.id === values().event ? accent.onButton : palette.ink,
      })} onClick={select}>
        <view class="text-sm font-medium truncate">{event.title}</view>
        <view class="text-xs">{date(start) + (event.allDay ? "" : " " + time(start))}</view>
      </view>;
    })}
    {() => first() + 5 < list().length && <view class="text-center rounded-lg hover:bg-fill-12" onClick={() => adjust(5)}>⌄</view>}
  </view>;
}
