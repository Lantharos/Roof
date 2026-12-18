import { createEffect, For, tw } from "@lantharos/adler";

import { writeSetting } from "./quick/state.ts";
import { contextMenu } from "./quick/anchor.tsx";
import { desktop, locked } from "../feeds.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { PanelFrame } from "./frame/frame.tsx";
import { createPanel } from "./frame/panel.ts";
import type { PanelPlace } from "./frame/placement.ts";
import { Scroller } from "../../../../../app/scroller.tsx";
import { Group } from "./notifications/group.tsx";
import { blockBanners } from "./notifications/queue.ts";
import { dismiss, groups, notices, see, shownNotices } from "./notifications/store.ts";
import { Calendar } from "./calendar/calendar.tsx";
import { Media } from "./media.tsx";

const frame = tw("w-[380px] flex-col gap-3.5 p-4 rounded-3xl glass bg-glass border border-ink/10 starting:opacity-0 starting:translate-y-14");
const leaving = tw("w-[380px] flex-col gap-3.5 p-4 rounded-3xl glass bg-glass border border-ink/10 opacity-0 translate-y-14");
const header = tw("flex items-center justify-between px-1 pt-1 h-[21px] starting:opacity-0 starting:translate-y-3 delay-[24ms]");
const clearAll = tw("px-2.5 py-2 rounded-full hover:bg-fill-10 active:bg-focus");
const list = tw("flex-col min-h-0 starting:opacity-0 starting:translate-y-3 delay-[40ms]");
const calendar = tw("flex-col shrink-0 starting:opacity-0 starting:translate-y-3 delay-[56ms]");

export const center = createPanel();

createEffect(() => blockBanners((center.shown() && !center.leaving()) || locked() === true));
createEffect(() => {
  if (center.shown()) see((notices() ?? []).map((notice) => notice.id));
});

function Notifications() {
  return () =>
    groups().length > 0 && [
      <view style={header}>
        <view class="text-[13px] font-semibold text-ink">{t("notifications-title")}</view>
        <view style={clearAll} onClick={() => dismiss(shownNotices().map((notice) => notice.id))}>
          <view class="text-xs text-ink">{t("notifications-clear-all")}</view>
        </view>
      </view>,
      <view style={list}>
        <Scroller>
          <view class="flex-col gap-2">
            <For each={groups} by={(group) => group.key}>
              {(group) => <Group group={group} close={center.close} />}
            </For>
          </view>
        </Scroller>
      </view>,
    ];
}

export function NotificationCenter(props: { place: PanelPlace }) {
  const menu = contextMenu(() => [
    { label: t("notifications-clear-all"), enabled: shownNotices().length > 0,
      run: () => dismiss(shownNotices().map(notice => notice.id)) },
    { label: t("notifications-lock-screen-content"), checked: !!desktop()?.lockContent,
      run: () => writeSetting("/com/lantharos/kestrel/lock-screen-content", String(!desktop()?.lockContent)) },
  ]);
  return (
    <PanelFrame onMenu={menu.show} surface="notifications" panel={center} place={props.place} shown={frame} leaving={leaving}>
      {menu.view}
      <Media />
      <Notifications />
      <view style={calendar}>
        <Calendar close={center.close} />
      </view>
    </PanelFrame>
  );
}
