import { formats, t } from "../../../../../../app/i18n/index.ts";
import { writable } from "../../panels/calendar/events.ts";
import { planEvent } from "../../panels/calendar/event/state.ts";
import { repeatText } from "../../panels/calendar/event/text.ts";
import { whenText } from "../../panels/calendar/event/when.ts";
import { plan } from "../../panels/calendar/phrase/phrase.ts";
import { opened } from "../../panels/frame/panel.ts";
import { center } from "../../panels/frame/status.ts";
import { closeStart } from "../state.ts";
import { symbolIcon } from "./icons.ts";
import type { SearchItem } from "./item.ts";

export function plannedItem(text: string): { item: SearchItem; asked: boolean } | undefined {
  if (!writable().length) return;
  const planned = plan(text, Date.now(), formats());
  const { title, when, asked, reminds, repeat, pattern } = planned;
  if (!title || !(when || asked)) return;
  return {
    asked,
    item: {
      key: "planned",
      title,
      description: [
        t(reminds ? "calendar-reminder-new" : "calendar-event-new"),
        when ? whenText(when.start, when.allDay) : t("calendar-event-pick-time"),
        repeat !== "never" && repeatText(repeat, pattern),
      ].filter(Boolean).join(" · "),
      icon: symbolIcon("x-office-calendar"),
      activate() {
        closeStart();
        planEvent(planned);
        if (!opened(center)) center.toggle();
      },
    },
  };
}
