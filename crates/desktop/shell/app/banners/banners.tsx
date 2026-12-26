import { onKey, open, createEffect, createMemo, createSignal, For, tw, untrack } from "@lantharos/adler";

import { leaveFocus, moveFocus } from "../../../../../app/focus/focus.ts";
import { palette, symbolicInk } from "../../../../../app/look/palette.ts";
import { accent } from "../../../../../app/look/accent.ts";
import { formats, t } from "../../../../../app/i18n/index.ts";
import { Reply } from "../panels/notifications/card.tsx";
import { IconButton } from "../button.tsx";
import { desktop } from "../feeds.ts";
import { MINUTE, wallClock } from "../../../../../app/session/time.ts";
import { panelGap, panelSide } from "../panels/frame/placement.ts";
import { blurBanner, focused, banners, closeBanner, editBanner, editing, hoverBanner, hoverStack } from "../panels/notifications/queue.ts";
import { activate, CRITICAL, dismiss, invoke, notices, sourceOf, type Notice } from "../panels/notifications/store.ts";
import { createSwipe } from "../panels/notifications/swipe.ts";

const shown = tw("w-[380px] flex-col p-3 rounded-[20px] glass bg-glass border border-ink/10 ease-arrive starting:opacity-0 starting:translate-y-12");
const leaving = tw("w-[380px] flex-col p-3 rounded-[20px] glass bg-glass border border-ink/10 opacity-0 translate-x-12");
const close = tw("p-[5px] rounded-lg hover:bg-fill-14");
const button = tw("grow flex justify-center px-3 py-[9px] rounded-full bg-fill-10 hover:bg-fill-18 active:squeeze");

function since(time: number, now: Date): string {
  if (now.getTime() - time < 60_000) return t("date-just-now");
  return new Date(time).toLocaleTimeString(formats(), { hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour ?? false });
}

const LINK = /(\b(?:https?:\/\/|www\.)[^\s<>"']*[^\s.,!?)\]>"'])/i;

function Word({ text }: { text: string }) {
  return <view class="mr-1">
    {text.split(LINK).map((part, index) => index % 2
      ? <view style={{ color: accent.primary }} class="hover:bg-fill-10" onClick={() => open(/^www\./i.test(part) ? "https://" + part : part)}>{part}</view>
      : part && <view>{part}</view>)}
  </view>;
}

function Body({ text }: { text: string }) {
  if (!LINK.test(text)) return <view class="text-[13px] text-ink-78">{text}</view>;
  return <view class="flex-col text-[13px] text-ink-78">
    {text.split("\n").map(line => <view class="flex-wrap min-h-4">
      {line.split(/\s+/).map(word => word && <Word text={word} />)}
    </view>)}
  </view>;
}

function Actions(props: { notice: () => Notice; selection: () => number }) {
  return () => {
    const notice = props.notice();
    if (notice.actions.length === 0 && !notice.reply) return null;
    return (
      <view class="flex gap-1.5 pt-2.5">
        {notice.reply && (
          <view style={() => props.selection() === 1 ? { ...button, background: palette.focus } : button} onClick={() => editBanner(notice.id)}>
            <view class="text-[13px] font-medium text-ink">{notice.reply.label || t("messages-reply")}</view>
          </view>
        )}
        <For each={() => props.notice().actions} by={(action) => action.key}>
          {(action) => (
            <view style={() => props.notice().actions.indexOf(action()) + Number(!!notice.reply) + 1 === props.selection() ? { ...button, background: palette.focus } : button} onClick={() => invoke(props.notice(), action().key)}>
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
  const active = () => focused() === props.id;
  const now = wallClock(() => MINUTE);
  const [choice, select] = createSignal(0);
  const selection = () => active() ? choice() : -1;
  onKey(key => {
    if (!active()) return;
    const current = notice();
    const length = current.actions.length + Number(!!current.reply) + 1;
    if (key.key === "Escape") return closeBanner(props.id);
    if (key.key === "Delete") return dismiss([props.id]);
    if (["Tab", "ISO_Left_Tab", "Left", "Right"].includes(key.key)) {
      const step = key.shift || key.key === "Left" || key.key === "ISO_Left_Tab" ? -1 : 1;
      return select((choice() + step + length) % length);
    }
    if (key.key !== "Return" && key.key !== "KP_Enter" && key.key !== "space") return;
    if (choice() === 0) return activate(current);
    if (current.reply && choice() === 1) return editBanner(props.id);
    const action = current.actions[choice() - 1 - Number(!!current.reply)];
    if (action) invoke(current, action.key);
  });
  const swipe = createSwipe(() => dismiss([props.id]), true);
  const source = () => sourceOf(notice());
  const replying = createMemo(() => editing() === props.id && !!notice().reply);
  const style = () => ({ ...(props.leaving() ? leaving : { ...shown, ...swipe.offset(), borderColor: selection() === 0 ? palette.ink : shown.borderColor }), layoutId: `banner-${props.id}` });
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
        {() => source().icon && <image class="size-4" src={source().icon!} fit="contain" tint={symbolicInk(source().icon!)} />}
        <view class="text-xs font-medium text-ink-72 truncate">{() => source().title}</view>
        <view class="grow text-xs text-ink-50">{() => since(notice().time, now())}</view>
        <IconButton icon="window-close" label={t("notifications-dismiss")} style={close} run={() => closeBanner(props.id)} />
      </view>
      <view class="text-sm font-semibold text-ink">{() => notice().title}</view>
      {() => !!notice().body && <Body text={notice().body} />}
      {() =>
        replying() ? (
          <view class="flex-col pt-2.5">
            <Reply notice={untrack(notice)} done={() => editBanner(null)} />
          </view>
        ) : (active() || hovered() || notice().expanded || notice().urgency === CRITICAL) && <Actions notice={notice} selection={selection} />
      }
    </view>
  );
}

export function Banners() {
  const any = createMemo(() => banners().length > 0);
  createEffect(() => {
    if (editing() === null) leaveFocus();
  });
  onKey((key) => {
    if (editing() !== null && !moveFocus(key) && key.key === "Escape") editBanner(null);
  });
  return () =>
    any() && (
      <popup side={panelSide()} align="end" gap={panelGap()} grab={editing() !== null || focused() !== null} onClose={() => { blurBanner(); editBanner(null); }}>
        <view class="flex-col items-end gap-2" onHover={hoverStack}>
          <For each={banners} by={(banner) => banner.id}>
            {(banner) => <Banner id={banner().id} leaving={() => banner().leaving} />}
          </For>
        </view>
      </popup>
    );
}
