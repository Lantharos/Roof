import { spawn, tw } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { center } from "../../frame/status.ts";
import { calendarTitle, hoursOf } from "../events.ts";
import { dateOf } from "../days.ts";
import { desktop } from "../../../feeds.ts";
import type { Draft } from "./draft.ts";
import { dayText } from "./when.ts";

const join = tw("flex justify-center px-4 py-2.5 rounded-full bg-fill-10 hover:bg-fill-16 active:squeeze text-sm font-medium text-ink");

export function Details(props: { draft: Draft }) {
  const event = props.draft.event!;
  const day = props.draft.day("start");
  return (
    <>
      <view class="text-lg font-semibold text-ink">{event.title}</view>
      <view class="flex-col gap-1 text-[13px] text-ink-72">
        <view>{() => [dayText(day), hoursOf(event, dateOf(day), desktop()?.twelveHour ?? false)].join(" · ")}</view>
        {event.location && <view>{event.location}</view>}
        <view class="flex items-center gap-2">
          <view class="size-2 rounded-full" style={{ background: event.color }} />
          <view class="grow truncate">{calendarTitle(event.calendarId)}</view>
        </view>
      </view>
      {event.joinUrl && (
        <view
          style={join}
          onClick={() => {
            center.close();
            spawn("xdg-open", event.joinUrl!);
          }}
        >
          {t("calendar-join")}
        </view>
      )}
    </>
  );
}
