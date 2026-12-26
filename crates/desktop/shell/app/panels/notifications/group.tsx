import { createMemo, createSignal, For, tw, untrack } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import { Stop } from "../../../../../../app/focus/stop.tsx";
import { symbolicInk } from "../../../../../../app/look/palette.ts";
import { IconButton } from "../../button.tsx";
import { Card } from "./card.tsx";
import { dismiss, type Group as GroupData, type Notice } from "./store.ts";
import { createSwipe, whenActive, type Swipe } from "./swipe.ts";

const COLLAPSED_COUNT = 2;
const groupStyle = tw("flex-col p-1.5 rounded-[18px] bg-fill-6 lens");
const header = tw("flex items-center gap-2 px-1.5 h-7");
const moreButton = tw("px-2.5 py-1.5 rounded-full hover:bg-fill-10");
const clearButton = tw("p-1.5 rounded-lg hover:bg-fill-13");

export function Group(props: { group: () => GroupData; close: () => void }) {
  const [expanded, setExpanded] = createSignal(false);
  const groupSwipe = createSwipe(() => dismiss(props.group().notices.map((notice) => notice.id)));
  const swipes = new Map<number, Swipe>();
  const swipeFor = (id: number) => {
    let swipe = swipes.get(id);
    if (!swipe) swipes.set(id, (swipe = createSwipe(() => dismiss([id]))));
    return swipe;
  };
  const single = createMemo(() => props.group().notices.length === 1);
  const hidden = () => props.group().notices.length - COLLAPSED_COUNT;
  const visible = createMemo<Notice[]>(() => {
    const notices = props.group().notices;
    const present = new Set(notices.map((notice) => notice.id));
    for (const id of swipes.keys()) if (!present.has(id)) swipes.delete(id);
    if (hidden() <= 0 && untrack(expanded)) setExpanded(false);
    return expanded() ? notices : notices.slice(0, COLLAPSED_COUNT);
  });
  const style = () => (single() ? { ...groupStyle, ...groupSwipe.offset() } : groupStyle);
  return (
    <view style={style} onDrag={whenActive(single, () => groupSwipe.drag)}>
      <view style={header}>
        {() => props.group().icon && <image class="size-4" src={props.group().icon!} fit="contain" tint={symbolicInk(props.group().icon!)} />}
        <view class="grow text-xs text-ink-65 truncate">{() => props.group().title}</view>
        {() =>
          hidden() > 0 && (
            <Stop style={moreButton} press={() => setExpanded(!expanded())}>
              <view class="text-xs text-ink">{() => (expanded() ? t("notifications-show-less") : t("notifications-more", { count: hidden() }))}</view>
            </Stop>
          )
        }
        <IconButton icon="edit-clear-all" label={() => t("notifications-clear-app", { app: props.group().title })} style={clearButton} run={groupSwipe.dismiss} />
      </view>
      <view class="flex-col gap-1">
        <For each={visible} by={(notice) => notice.id}>
          {(notice) => <Card notice={notice} swipe={() => (single() ? groupSwipe : swipeFor(notice().id))} moves={() => !single()} close={props.close} />}
        </For>
      </view>
    </view>
  );
}
