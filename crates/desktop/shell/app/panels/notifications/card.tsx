import { createMemo, createSignal, For, open, tw, untrack } from "@lantharos/adler";
import { app } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import { Stop } from "../../../../../../app/focus/stop.tsx";
import { IconButton } from "../../button.tsx";
import { MenuAnchor, type MenuAt } from "../../../../../../app/menu/anchor.tsx";
import { Field } from "./field.tsx";
import { activate, invoke, reply, type Notice } from "./store.ts";
import { whenActive, type Swipe } from "./swipe.ts";

const body = tw("grow flex-col gap-1.5 p-1.5 rounded-lg hover:bg-fill-13 active:squeeze");
const dismissButton = tw("p-2 mr-1 rounded-lg hover:bg-fill-13");
const actionButton = tw("grow flex justify-center px-3 py-2.5 rounded-full bg-fill-8 hover:bg-fill-13 active:squeeze");
const sendButton = tw("p-[9px] rounded-full bg-fill-10 hover:bg-fill-18");
const cardStyle = tw("flex-col gap-0.5");

export function Reply(props: { notice: Notice; done: () => void }) {
  const submit = (text: string) => {
    reply(props.notice, text);
    props.done();
  };
  const send = () => {
    const text = field.text().trim();
    if (text) submit(text);
  };
  const field = Field({
    placeholder: props.notice.reply?.placeholder || t("messages-reply-placeholder"),
    submit,
    cancel: props.done,
  });
  return (
    <view class="flex gap-1.5">
      {field.node}
      <IconButton icon="mail-send" label={t("notifications-send-reply")} style={sendButton} run={send} />
    </view>
  );
}

function Actions(props: { notice: () => Notice; close: () => void; dismiss: () => void }) {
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
                <Stop style={actionButton} press={() => setReplying(true)} remove={props.dismiss}>
                  <view class="text-[13px] text-ink">{props.notice().reply!.label || t("messages-reply")}</view>
                </Stop>
              ),
              <For each={() => props.notice().actions} by={(action) => action.key}>
                {(action) => (
                  <Stop
                    style={actionButton}
                    remove={props.dismiss}
                    press={() => {
                      if (!props.notice().resident) props.close();
                      invoke(props.notice(), action().key);
                    }}
                  >
                    <view class="text-[13px] text-ink">{() => action().label}</view>
                  </Stop>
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
          open(`schelf:app?${encodeURIComponent(id)}`);
        },
      });
    }
    return items;
  };
  const show = (x: number, y: number) => setMenu({ x, y, entries });
  const style = () => (props.moves() ? { ...cardStyle, ...props.swipe().offset() } : cardStyle);
  return (
    <view style={style} onDrag={whenActive(props.moves, () => props.swipe().drag)} onMenu={show}>
      <view class="flex items-start">
        <Stop style={body} label={() => props.notice().title} press={openNotice} menu={show} remove={dismiss}>
          <view class="text-[13px] font-semibold text-ink">{() => props.notice().title}</view>
          {() => !!props.notice().body && <view class="text-xs text-ink-65">{props.notice().body}</view>}
        </Stop>
        <IconButton icon="window-close" label={t("notifications-dismiss")} style={dismissButton} run={dismiss} remove={dismiss} />
      </view>
      <Actions notice={props.notice} close={props.close} dismiss={dismiss} />
      {() => {
        const at = menu();
        return at && <MenuAnchor at={at} close={() => setMenu(null)} />;
      }}
    </view>
  );
}
