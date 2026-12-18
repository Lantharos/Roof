import { createEffect, feed, post } from "@lantharos/adler";

import { formats, t } from "../../../../../../app/i18n/index.ts";
import { events } from "./events.ts";

export function followReminders() {
  const alarm = feed<object>("alarm");
  let checked = Date.now();
  createEffect(() => {
    alarm();
    const now = Date.now();
    let next = Infinity;
    for (const event of events()) {
      for (const at of event.alerts ?? []) {
        if (at > now) {
          next = Math.min(next, at);
          continue;
        }
        if (at <= checked) continue;
        const when = new Date(event.start).toLocaleString(formats(), {
          dateStyle: "medium", timeStyle: event.allDay ? undefined : "short",
        });
        const link = event.joinUrl && /^https?:\/\//i.test(event.joinUrl) ? event.joinUrl : undefined;
        post("reminder", {
          source: t("calendar-source"), title: event.title,
          body: [when, event.location].filter(Boolean).join("\n"),
          link, join: link && t("calendar-join"),
        });
      }
    }
    checked = now;
    post("alarm-at", Number.isFinite(next) ? next : 0);
  });
}
