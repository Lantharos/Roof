import { For, spawn, tw } from "@lantharos/adler";

import { Stop } from "../../../../../../app/focus/stop.tsx";
import { t } from "../../../../../../app/i18n/index.ts";
import { desktop } from "../../feeds.ts";
import { between, hoursOf } from "./events.ts";

const row = tw("flex gap-2.5 px-2 py-[7px] rounded-xl");
const bar = tw("w-[3px] rounded-sm");
const join = tw("px-2.5 py-2 rounded-full bg-fill-10 hover:bg-fill-16 active:squeeze");

export function Agenda(props: { day: () => Date; close: () => void }) {
  const listed = () => {
    const day = props.day();
    const start = day.getTime();
    return between(start, new Date(day.getFullYear(), day.getMonth(), day.getDate() + 1).getTime());
  };
  return () =>
    listed().length > 0 && (
      <view class="flex-col gap-0.5 max-h-[232px] overflow-hidden">
        <For each={listed} by={(event) => event.id}>
          {(event) => (
            <view style={row}>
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
                      spawn("xdg-open", event().joinUrl!);
                    }}
                  >
                    <view class="text-xs font-semibold text-ink">{t("calendar-join")}</view>
                  </Stop>
                )
              }
            </view>
          )}
        </For>
      </view>
    );
}
