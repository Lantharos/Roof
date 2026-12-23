import { app, createMemo, createSignal, For, spawn, tw, untrack } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import { Glyph } from "../../glyph.tsx";
import { MenuAnchor, type MenuAt } from "../../../../../../app/menu/anchor.tsx";
import { Field } from "./field.tsx";
import { activate, invoke, reply, type Notice } from "./store.ts";
import { whenActive, type Swipe } from "./swipe.ts";

const open = tw("grow flex-col gap-1.5 p-1.5 rounded-lg hover:bg-fill-13 active:squeeze");
const dismissButton = tw("p-2 rounded-lg hover:bg-fill-13");
const actionButton = tw("grow flex justify-center px-3 py-2.5 rounded-full bg-fill-8 hover:bg-fill-13 active:squeeze");
const sendButton = tw("p-[9px] rounded-full bg-fill-10 hover:bg-fill-18");
const cardStyle = tw("flex-col gap-0.5");

export function Reply(props: { notice: Notice; done: () => void }) {
  const submit = (text: string) => {
    reply(props.notice, text);
    props.done();
  };
  const field = Field({
    placeholder: props.notice.reply?.placeholder || t("messages-reply-placeholder"),
    submit,
    cancel: props.done,
  });
  return (
    <view class="flex gap-1.5">
      {field.node}
      <view style={sendButton} onClick={() => field.text().trim() && submit(field.text().trim())}>
        <Glyph name="mail-send" />
      </view>
    </view>
  );
}

function Actions(props: { notice: () => Notice; close: () => void }) {
  const [replying, setReplying] = createSignal(false);
  const has = createMemo(() => props.notice().actions.length > 0 || !!props.notice().reply);
  return () =>
    has() && (
      <view class="flex-col gap-1.5 px-1.5 pt-0.5 pb-1.5">
        {() =>
          replying() ? (
            <Reply notice={untrack(props.notice)} done={() => setReplying(false)} />
          ) : (
            [
              props.notice().reply && (
                <view style={actionButton} onClick={() => setReplying(true)}>
                  <view class="text-[13px] text-ink">{props.notice().reply!.label || t("messages-reply")}</view>
                </view>
              ),
              <For each={() => props.notice().actions} by={(action) => action.key}>
                {(action) => (
                  <view
                    style={actionButton}
                    onClick={() => {
                      if (!props.notice().resident) props.close();
                      invoke(props.notice(), action().key);
                    }}
                  >
                    <view class="text-[13px] text-ink">{() => action().label}</view>
                  </view>
                )}
              </For>,
            ]
          )
        }
      </view>
    );
}

export function Card(props: { notice: () => Notice; swipe: () => Swipe; moves: () => boolean; close: () => void }) {
  const [menu, setMenu] = createSignal<MenuAt | null>(null);
  const openNotice = () => {
    props.close();
    activate(props.notice());
  };
  const dismiss = () => props.swipe().dismiss();
  const entries = () => {
    const items = [
      { label: t("notifications-open"), run: openNotice },
      { label: t("notifications-dismiss"), run: dismiss },
    ];
    const id = props.notice().app;
    if (id && app(id).launchable) {
      items.push({
        label: t("notifications-settings"),
        run: () => {
          props.close();
          spawn("gio", "open", `schelf:app?${encodeURIComponent(id)}`);
        },
      });
    }
    return items;
  };
  const style = () => (props.moves() ? { ...cardStyle, ...props.swipe().offset() } : cardStyle);
  return (
    <view style={style} onDrag={whenActive(props.moves, () => props.swipe().drag)} onMenu={(x, y) => setMenu({ x, y, entries })}>
      <view class="flex items-start">
        <view style={open} onClick={openNotice}>
          <view class="text-[13px] font-semibold text-ink">{() => props.notice().title}</view>
          {() => props.notice().body && <view class="text-xs text-ink-65">{props.notice().body}</view>}
        </view>
        <view style={dismissButton} onClick={dismiss}>
          <Glyph name="window-close" />
        </view>
      </view>
      <Actions notice={props.notice} close={props.close} />
      {() => {
        const at = menu();
        return at && <MenuAnchor at={at} close={() => setMenu(null)} />;
      }}
    </view>
  );
}
