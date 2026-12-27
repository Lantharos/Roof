import { createMemo, For, open, tw } from "@lantharos/adler";

import { Stop } from "../../../../../../app/focus/stop.tsx";
import { t } from "../../../../../../app/i18n/index.ts";
import { Scroller } from "../../../../../../app/controls/scroller.tsx";
import { desktop } from "../../feeds.ts";
import { dayNumber } from "./days.ts";
import { openEvent, shown } from "./event/state.ts";
import { between, hoursOf } from "./events.ts";

const row = tw("flex gap-2.5 px-2 py-[7px] rounded-xl hover:bg-fill-10 active:bg-fill-16");
const opened = tw("flex gap-2.5 px-2 py-[7px] rounded-xl bg-fill-10");
const bar = tw("w-[3px] rounded-sm");
const join = tw("px-2.5 py-2 rounded-full bg-fill-10 hover:bg-fill-16 active:squeeze");

export function Agenda(props: { day: () => Date; close: () => void }) {
  const listed = createMemo(() => {
    const day = props.day();
    const start = day.getTime();
    return between(start, new Date(day.getFullYear(), day.getMonth(), day.getDate() + 1).getTime());
  });
  const empty = createMemo(() => listed().length === 0);
  return (
    <view class="flex-col min-h-[45px] max-h-[118px]">
      {() => empty() ? <view class="grow flex items-center justify-center text-[13px] text-ink-55">{t("calendar-no-events")}</view> : (
        <Scroller>
          <view class="flex-col gap-0.5">
            <For each={listed} by={(event) => event.id}>
              {(event) => (
                <Stop style={() => (shown()?.event?.id === event().id ? opened : row)} label={() => event().title} press={() => openEvent(dayNumber(props.day()), event())}>
                  <view style={() => ({ ...bar, background: event().color })} />
                  <view class="grow flex-col justify-center">
                    <view class="text-[13px] font-semibold text-ink truncate">{() => event().title}</view>
                    <view class="text-xs text-ink-55 truncate">
                      {() => [hoursOf(event(), props.day(), desktop()?.twelveHour ?? false), event().location].filter(Boolean).join(" · ")}
                    </view>
                  </view>
                  {() =>
                    event().joinUrl && (
                      <Stop
                        style={join}
                        press={() => {
                          props.close();
                          open(event().joinUrl!);
                        }}
                      >
                        <view class="text-xs font-semibold text-ink">{t("calendar-join")}</view>
                      </Stop>
                    )
                  }
                </Stop>
              )}
            </For>
          </view>
        </Scroller>
      )}
    </view>
  );
}
