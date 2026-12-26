import { createEffect, createMemo, For, tw, type Style } from "@lantharos/adler";

import { writeSetting } from "./quick/state.ts";
import { Stop } from "../../../../../app/focus/stop.tsx";
import { contextMenu } from "../../../../../app/menu/anchor.tsx";
import { desktop, locked } from "../feeds.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { PanelFrame } from "./frame/frame.tsx";
import type { PanelPlace } from "./frame/placement.ts";
import { center } from "./frame/status.ts";
import { Scroller } from "../../../../../app/controls/scroller.tsx";
import { Group } from "./notifications/group.tsx";
import { blockBanners } from "./notifications/queue.ts";
import { dismiss, groups, notices, see, shownNotices } from "./notifications/store.ts";
import { Calendar } from "./calendar/calendar.tsx";
import { EventPanel } from "./calendar/event/panel.tsx";
import { Media } from "./media.tsx";

const frame = tw("w-[380px] flex-col p-4 rounded-3xl glass bg-glass border border-ink/10");
const header = tw("flex items-center justify-between pl-2 pt-1 h-[21px]");
const clearAll = tw("px-2.5 py-2 rounded-full hover:bg-fill-10 active:bg-focus");
const list = tw("flex-col min-h-0");
const calendar = tw("flex-col shrink-0");

createEffect(() => blockBanners((center.shown() && !center.leaving()) || locked() === true));
createEffect(() => {
  if (center.shown()) see((notices() ?? []).map((notice) => notice.id));
});

const clear = () => dismiss(shownNotices().map((notice) => notice.id));

function Notifications() {
  const any = createMemo(() => groups().length > 0);
  return () =>
    any() && [
      <view style={header}>
        <view class="text-[13px] font-semibold text-ink">{t("notifications-title")}</view>
        <Stop style={clearAll} press={clear}>
          <view class="text-xs text-ink">{t("notifications-clear-all")}</view>
        </Stop>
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

export function NotificationCenter(props: { entry?: Style; place: PanelPlace }) {
  const menu = contextMenu(() => [
    { label: t("notifications-clear-all"), enabled: shownNotices().length > 0, run: clear },
    { label: t("notifications-lock-screen-content"), checked: !!desktop()?.lockContent,
      run: () => writeSetting("/com/lantharos/luft/lock-screen-content", String(!desktop()?.lockContent)) },
  ]);
  return (
    <PanelFrame onMenu={menu.show} surface="notifications" style={frame}>
      {menu.view}
      <EventPanel place={props.place} />
      <view class="flex-col min-h-0 gap-3.5" style={props.entry}>
        <Media />
        <Notifications />
        <view style={calendar}>
          <Calendar close={center.close} />
        </view>
      </view>
    </PanelFrame>
  );
}
