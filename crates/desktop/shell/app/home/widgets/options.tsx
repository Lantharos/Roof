import { createSignal, untrack } from "@lantharos/adler";
import { accent } from "../../../../../../app/accent.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { act } from "../../extensions/state.ts";
import { editor, Entry } from "../../extensions/views/text.tsx";
import { defaultZones, validZones } from "./clocks.tsx";
import { Calendars, Moments, Papers } from "./choices.tsx";
import { title, type Widget } from "./model.ts";
import { isEnter } from "../../../../../../app/keys.ts";

export const editable = (kind: string) => ["month", "agenda", "clock", "analog", "world", "sticky", "quick", "countdown", "photo", "stack"].includes(kind);

export function Options({ current, close }: Widget & { close: () => void }) {
  const { control, builtin, options, box } = current();
  const note = builtin === "sticky" || builtin === "quick";
  const photo = builtin === "photo" || builtin === "stack";
  const cities = builtin === "clock" || builtin === "world";
  const fields = editor();
  const [values, set] = createSignal({ ...options });
  const [event, byEvent] = createSignal(!!options?.event);
  const [invalid, error] = createSignal(false);
  function update(key: string, value: string) {
    set({ ...values(), [key]: value });
    error(false);
  }
  function save() {
    const { date, time } = values();
    const when = new Date((date || "") + "T" + (time || "00:00"));
    const valid = date && /^\d{4}-\d{2}-\d{2}$/.test(date) && (!time || /^\d{2}:\d{2}$/.test(time)) &&
      when.getDate() === Number(date.slice(-2)) && when.getMonth() === Number(date.slice(5, 7)) - 1;
    if ((cities && !validZones(values().cities || defaultZones)) ||
        (builtin === "countdown" && (!valid || (event() && !values().event)))) {
      error(true);
      return;
    }
    act(control, "options", values());
    close();
  }
  function field(key: string, placeholder: string, initial = "") {
    const seed = untrack(values)[key] ?? initial;
    return <Entry edit={fields} node={() => ({ type: "entry", text: seed, placeholder })}
      change={value => update(key, value)} />;
  }
  return <layer class="relative w-full h-full items-center justify-center" place={() => ({
    output: box!.output, anchor: ["top", "bottom", "left", "right"], width: 0, height: 0, exclusiveZone: -1,
    level: "overlay", keyboard: "exclusive",
  })} onKey={key => {
    if (key.key === "Escape") close();
    else if (isEnter(key)) save();
    else fields.key(key);
  }}>
    <view class="absolute inset-0" onClick={close} />
    <view class="w-[380px] flex-col glass bg-glass p-5 rounded-3xl gap-3 text-ink">
      <view class="text-lg font-semibold">{title(current())}</view>
      {cities && field("cities", t("widget-cities"), defaultZones)}
      {builtin === "sticky" && <>
        <Papers values={values} update={update} />
        {field("title", t("widget-note-title"))}
      </>}
      {(builtin === "month" || builtin === "agenda") && <Calendars values={values} update={update} />}
      {note && field("text", t("widget-write"))}
      {photo && field("source", t("widget-source"))}
      {builtin === "stack" && <view class="items-center gap-2">
        {[5, 60, 1440].map(minutes => <view class="rounded-full px-3 py-2 hover:bg-fill-12 text-sm"
          style={() => ({ background: Number(values().interval ?? 5) === minutes ? accent.button : undefined,
            color: Number(values().interval ?? 5) === minutes ? accent.onButton : undefined })}
          onClick={() => update("interval", String(minutes))}>{t(minutes === 5 ? "widget-five" : minutes === 60 ? "widget-hourly" : "widget-daily")}</view>)}
      </view>}
      {builtin === "countdown" && <>
        {field("label", t("widget-label"))}
        <view class="gap-1">
          {[false, true].map(fromCalendar => <view class="rounded-full px-3 py-2 text-[13px] hover:bg-fill-12"
            style={() => ({ background: fromCalendar === event() ? accent.button : undefined,
              color: fromCalendar === event() ? accent.onButton : undefined })}
            onClick={() => {
              byEvent(fromCalendar);
              if (!fromCalendar) { update("event", ""); update("eventName", ""); }
            }}>{t(fromCalendar ? "widget-choose-event" : "widget-choose-date")}</view>)}
        </view>
        {() => event() ? <Moments values={values} update={update} /> : <>
          {field("date", t("widget-date"))}
          {field("time", t("widget-time"))}
        </>}
      </>}
      {builtin === "analog" && <view class="rounded-xl p-2 hover:bg-fill-12 text-sm"
        onClick={() => update("seconds", values().seconds === "off" ? "on" : "off")}>
        {() => (values().seconds === "off" ? "" : "✓  ") + t("widget-seconds")}
      </view>}
      {() => invalid() && <view class="text-xs">{t(cities ? "widget-invalid-city" : "widget-invalid-date")}</view>}
      <view class="flex justify-end gap-1">
        <view class="rounded-full px-4 py-2 hover:bg-fill-12 text-sm" onClick={close}>{t("home-cancel")}</view>
        <view class="rounded-full px-4 py-2 text-sm" style={{ background: accent.button, color: accent.onButton }} onClick={save}>
          {t("home-done")}
        </view>
      </view>
    </view>
  </layer>;
}
