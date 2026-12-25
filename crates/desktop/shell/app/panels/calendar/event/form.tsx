import { createSignal, tw, type Key, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../../app/accent.ts";
import { t } from "../../../../../../../app/i18n/index.ts";
import { Menu } from "../../../../../../../app/menu/menu.tsx";
import { editor, Entry } from "../../../extensions/views/text.tsx";
import { Spinner } from "../../../../../../../app/spinner.tsx";
import { calendarOf, calendarTitle, writable } from "../events.ts";
import { Details } from "./details.tsx";
import type { Draft, Repeat } from "./draft.ts";
import { Choice, Day, Pressable, Row, Time, Toggle } from "./fields.tsx";
import { busy, closeEvent, problem, remove, save, type Scope } from "./state.ts";

const REPEATS: Record<Repeat, string> = {
  never: "calendar-repeat-never",
  daily: "calendar-repeat-daily",
  weekly: "calendar-repeat-weekly",
  monthly: "calendar-repeat-monthly",
  yearly: "calendar-repeat-yearly",
  custom: "calendar-repeat-custom",
};
const PROBLEMS: Record<string, string> = {
  offline: "calendar-problem-offline",
  unavailable: "calendar-problem-unavailable",
  signIn: "calendar-problem-sign-in",
  readOnly: "calendar-problem-read-only",
  gone: "calendar-problem-gone",
  changed: "calendar-problem-changed",
  refused: "calendar-problem-refused",
  unmovable: "calendar-problem-unmovable",
  fixedRepeat: "calendar-problem-fixed-repeat",
  crossing: "calendar-problem-crossing",
};
const REMINDERS = [null, 0, 10, 60, 1440];
const choice = tw("text-[13px] text-ink max-w-[170px] truncate");
const quiet = tw("rounded-full px-4 py-2 text-sm text-ink hover:bg-fill-12 active:squeeze");
const destructive: Style = { ...tw("rounded-full px-3.5 py-1.5 text-sm text-danger hover:bg-danger-wash active:squeeze"), margin: [0, 0, 0, -16] };
const primary = tw("flex items-center justify-center min-w-[72px] h-[35px] rounded-full px-4 text-sm font-medium active:squeeze");

function reminderText(minutes: number | null): string {
  if (minutes === null) return t("calendar-reminder-none");
  if (minutes === 0) return t("calendar-reminder-start");
  if (minutes % 1440 === 0) return t("calendar-reminder-days", { count: minutes / 1440 });
  if (minutes % 60 === 0) return t("calendar-reminder-hours", { count: minutes / 60 });
  return t("calendar-reminder-minutes", { count: minutes });
}

export function Form(props: { draft: Draft; keys: (listener: (key: Key) => void) => void }) {
  const { draft } = props;
  const { event } = draft;
  const edit = editor();
  const repeats = !!event && event.repeat !== "never";
  const [asking, ask] = createSignal<"save" | "delete" | null>(null);
  const apply = (what: "save" | "delete", scope: Scope) => (what === "save" ? save(draft, scope) : remove(event!, scope));
  const press = (what: "save" | "delete") => {
    if (what === "save" && !draft.ready()) return;
    if (what === "delete" || (repeats && draft.repeat() === event.repeat)) ask(what);
    else apply(what, "all");
  };
  const scopes = (what: "save" | "delete", align: "start" | "end") => () =>
    asking() === what && (
      <Menu
        side="top"
        align={align}
        entries={() =>
          repeats
            ? [
                { label: t("calendar-event-only-this"), run: () => apply(what, "one") },
                { label: t("calendar-event-all"), run: () => apply(what, "all") },
              ]
            : [{ label: t("calendar-event-delete-this"), run: () => apply(what, "all") }]
        }
        onClose={() => ask(null)}
      />
    );
  const keys = (key: Key) => {
    if (key.key !== "Return" && key.key !== "KP_Enter") return edit.key(key);
    const enter = edit.focused()?.enter;
    if (enter) enter();
    else press("save");
  };
  props.keys(keys);

  const repeatEntries = () =>
    (Object.keys(REPEATS) as Repeat[]).filter((repeat) => repeat !== "custom" || event?.repeat === "custom").map((repeat) => ({
      label: t(REPEATS[repeat]),
      checked: draft.repeat() === repeat,
      run: () => draft.setRepeat(repeat),
    }));
  const reminderEntries = () =>
    [...new Set([...REMINDERS, event?.reminder ?? null])].map((minutes) => ({
      label: reminderText(minutes),
      checked: draft.reminder() === minutes,
      run: () => draft.setReminder(minutes),
    }));
  const calendarEntries = () =>
    writable().map((calendar) => ({
      label: calendarTitle(calendar.id),
      checked: draft.calendar() === calendar.id,
      run: () => draft.setCalendar(calendar.id),
    }));

  const reminder = () => (
    <Row label={t("calendar-event-reminder")}>
      <Choice edit={edit} entries={reminderEntries}>
        <view style={choice}>{() => reminderText(draft.reminder())}</view>
      </Choice>
    </Row>
  );
  const fields = () => (
    <>
      <view class="text-lg font-semibold text-ink">{t(event ? "calendar-event-edit" : "calendar-event-new")}</view>
      <Entry edit={edit} node={() => ({ type: "entry", text: event?.title ?? "", placeholder: t("calendar-event-title") })} change={draft.setTitle} />
      <view class="flex-col">
        <Row label={t("calendar-all-day")}>
          <Toggle edit={edit} on={draft.allDay} toggle={draft.toggleAllDay} />
        </Row>
        {(["start", "end"] as const).map((moment) => (
          <Row label={t(moment === "start" ? "calendar-event-starts" : "calendar-event-ends")}>
            <Day edit={edit} draft={draft} moment={moment} />
            <Time edit={edit} draft={draft} moment={moment} keys={keys} />
          </Row>
        ))}
        <Row label={t("calendar-event-repeat")}>
          <Choice edit={edit} entries={repeatEntries}>
            <view style={choice}>{() => t(REPEATS[draft.repeat()])}</view>
          </Choice>
        </Row>
        {reminder()}
        <Row label={t("calendar-source")}>
          <Choice edit={edit} entries={calendarEntries}>
            <view class="size-2 rounded-full" style={() => ({ background: calendarOf(draft.calendar())?.color })} />
            <view style={choice}>{() => calendarTitle(draft.calendar())}</view>
          </Choice>
        </Row>
      </view>
      <Entry edit={edit} node={() => ({ type: "entry", text: event?.location ?? "", placeholder: t("calendar-event-place") })} change={draft.setLocation} />
    </>
  );

  return (
    <view class="flex-col gap-2.5">
      {draft.access === "full" ? fields() : <><Details draft={draft} />{reminder()}</>}
      {() => {
        const found = problem();
        return found && <view class="text-[13px] text-danger">{t(PROBLEMS[found] ?? "calendar-problem-failed")}</view>;
      }}
      <view class="flex items-center gap-1 pt-1">
        {event && (
          <Pressable edit={edit} style={() => destructive} press={() => press("delete")} enter={() => press("delete")}>
            <view>{t("calendar-event-delete")}</view>
            {scopes("delete", "start")}
          </Pressable>
        )}
        <view class="grow" />
        <view style={quiet} onClick={closeEvent}>
          {t("calendar-event-cancel")}
        </view>
        <view
          style={() => ({ ...primary, background: accent.button, hover: { background: accent.buttonHover }, color: accent.onButton, opacity: draft.ready() ? 1 : 0.5 })}
          onClick={() => press("save")}
        >
          {() => (busy() ? <Spinner size={16} tint={accent.onButton} /> : <view>{t(event ? "calendar-event-save" : "calendar-event-add")}</view>)}
          {scopes("save", "end")}
        </view>
      </view>
    </view>
  );
}
