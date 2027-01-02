import { createEffect, untrack } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import type { CalendarEvent } from "./events.ts";
import { whenText } from "./event/when.ts";

type Alert = Pick<CalendarEvent, "id" | "title" | "start" | "end" | "allDay" | "location" | "joinUrl">;

const SNOOZES = [10, 60];
const EVENT_SNOOZES = [5];

const snooze = (minutes: number) => ["snooze-" + minutes, minutes < 60 ? t("calendar-snooze-minutes", { count: minutes }) : t("calendar-snooze-hours", { count: minutes / 60 })];

function ring({ id, title, start, end, allDay, location, joinUrl }: Alert) {
  const reminds = start === end;
  const link = joinUrl && /^https?:\/\//i.test(joinUrl) ? joinUrl : undefined;
  const snoozes = reminds || allDay ? SNOOZES : EVENT_SNOOZES;
  post("notice", {
    key: "calendar/" + id, alert: id, title, link, stays: reminds,
    icon: "x-office-calendar-symbolic", sound: "message-new-instant", source: t("calendar-source"),
    body: [whenText(start, allDay), location].filter(Boolean).join("\n"),
    actions: [...(link ? [["join", t("calendar-join")]] : []), ...snoozes.map(snooze)],
  });
}

export function followAlerts() {
  const alerts = feed<Alert[]>("calendar-alerts");
  createEffect(() => {
    const ringing = alerts() ?? [];
    untrack(() => ringing.forEach(ring));
  });
}
