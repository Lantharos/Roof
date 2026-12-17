import { createMemo, createSignal, For, tw, untrack } from "@lantharos/adler";

import { formats, t } from "../../../../../app/i18n/index.ts";
import { Reply } from "../panels/notifications/card.tsx";
import { Glyph } from "../glyph.tsx";
import { panelGap, panelSide } from "../panels/frame/placement.ts";
import { banners, closeBanner, editBanner, editing, hoverBanner, hoverStack } from "../panels/notifications/queue.ts";
import { activate, CRITICAL, dismiss, invoke, notices, sourceOf, type Notice } from "../panels/notifications/store.ts";
import { createSwipe } from "../panels/notifications/swipe.ts";

const shown = tw("w-[380px] flex-col p-3 rounded-[20px] glass bg-glass border border-ink/10 ease-arrive starting:opacity-0 starting:translate-y-12");
const leaving = tw("w-[380px] flex-col p-3 rounded-[20px] glass bg-glass border border-ink/10 opacity-0 translate-x-12");
const close = tw("p-[5px] rounded-lg hover:bg-fill-14");
const button = tw("grow flex justify-center px-3 py-[9px] rounded-full bg-fill-10 hover:bg-fill-18 active:squeeze");

function since(time: number): string {
  const minutes = Math.floor((Date.now() - time) / 60_000);
  if (minutes < 1) return t("date-just-now");
  return new Date(time).toLocaleTimeString(formats(), { hour: "numeric", minute: "2-digit" });
}

function Actions(props: { notice: () => Notice }) {
  return () => {
    const notice = props.notice();
    if (notice.actions.length === 0 && !notice.reply) return null;
    return (
      <view class="flex gap-1.5 pt-2.5">
        {notice.reply && (
          <view style={button} onClick={() => editBanner(notice.id)}>
            <view class="text-[13px] font-medium text-ink">{notice.reply.label || t("messages-reply")}</view>
          </view>
        )}
        <For each={() => props.notice().actions} by={(action) => action.key}>
          {(action) => (
            <view style={button} onClick={() => invoke(props.notice(), action().key)}>
              <view class="text-[13px] font-medium text-ink">{() => action().label}</view>
            </view>
          )}
        </For>
      </view>
    );
  };
}

function Banner(props: { id: number; leaving: () => boolean }) {
  const found = createMemo(() => notices()?.find((notice) => notice.id === props.id));
  const first = found();
  if (!first) return null;
  let last = first;
  const notice = () => (last = found() ?? last);
  const swipe = createSwipe(() => dismiss([props.id]), true);
  const source = () => sourceOf(notice());
  const replying = createMemo(() => editing() === props.id && !!notice().reply);
  const style = () => ({ ...(props.leaving() ? leaving : { ...shown, ...swipe.offset() }), layoutId: `banner-${props.id}` });
  const [hovered, setHovered] = createSignal(false);
  return (
    <view
      style={style}
      onDrag={swipe.drag}
      onClick={() => editing() === null && activate(notice())}
      onHover={(inside) => {
        setHovered(inside);
        hoverBanner(props.id, inside);
      }}
    >
      <view class="flex items-center gap-1.5 h-4 mb-2">
        {() => source().icon && <image class="size-4" src={source().icon!} fit="contain" />}
        <view class="text-xs font-medium text-ink-72 truncate">{() => source().title}</view>
        <view class="grow text-xs text-ink-50">{since(notice().time)}</view>
        <view style={close} onClick={() => closeBanner(props.id)}>
          <Glyph name="window-close" />
        </view>
      </view>
      <view class="text-sm font-semibold text-ink">{() => notice().title}</view>
      {() => notice().body && <view class="text-[13px] text-ink-78">{notice().body}</view>}
      {() =>
        replying() ? (
          <view class="flex-col pt-2.5">
            <Reply notice={untrack(notice)} done={() => editBanner(null)} />
          </view>
        ) : (hovered() || notice().expanded || notice().urgency === CRITICAL) && <Actions notice={notice} />
      }
    </view>
  );
}

export function Banners() {
  const any = createMemo(() => banners().length > 0);
  return () =>
    any() && (
      <popup side={panelSide()} align="end" gap={panelGap()} grab={editing() !== null} onClose={() => editBanner(null)}>
        <view class="flex-col items-end gap-2" onHover={hoverStack}>
          <For each={banners} by={(banner) => banner.id}>
            {(banner) => <Banner id={banner().id} leaving={() => banner().leaving} />}
          </For>
        </view>
      </popup>
    );
}
