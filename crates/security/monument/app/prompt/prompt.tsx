import { createEffect, createMemo, createSignal, onCleanup, symbol, untrack, type Accessor, type Child, type Style } from "@lantharos/adler";

import { palette } from "../../../../../app/look/palette.ts";
import type { Conversation } from "../../../../../app/sign-in/conversation.ts";
import { onFreeKey } from "../keys.ts";
import { edit, followRecovery, RecoveryBox } from "./recovery.tsx";
import type { SignInPanel } from "./panel.tsx";
import { shaker } from "../../../../../app/sign-in/shake.ts";

export interface Shown {
  name: string;
  icon: string | null;
}

export type Talk = Pick<Conversation, "busy" | "recovery" | "hint" | "secret" | "told" | "submit" | "quiet" | "failures">;

function Avatar(props: { person: Accessor<Shown | null | undefined> }) {
  return (
    <view class="size-[94px] items-center justify-center">
      {() => {
        const icon = props.person()?.icon;
        return icon ? (
          <image class="size-[76px] rounded-full" src={icon} fit="cover" />
        ) : (
          <view class="size-[76px] items-center justify-center rounded-full bg-fill-12">
            <image class="size-11" src={symbol("avatar-default")} fit="contain" tint={palette["ink-94"]} />
          </view>
        );
      }}
    </view>
  );
}

/** What is typed into the prompt. */
export interface Entry {
  text: Accessor<string>;
  revealed: Accessor<boolean>;
  recoveryPaused: Accessor<boolean>;
  offset: Accessor<number>;
  shake: () => void;
  focus: () => void;
  reveal: () => void;
  submit: () => void;
}

export interface PromptProps {
  person: Accessor<Shown | null | undefined>;
  conversation: Talk;
  panel: SignInPanel;
  awake: Accessor<boolean>;
  align: Accessor<"start" | "center" | "end">;
  wake: () => void;
  sleep: () => void;
  entry: (entry: Entry) => Child;
  /** What is typed is for this, and gone once it changes. */
  subject: Accessor<string>;
  typing: () => boolean;
}

const MODIFIERS = ["Shift_L", "Shift_R", "Control_L", "Control_R", "Alt_L", "Alt_R", "Super_L", "Super_R", "Caps_Lock", "Num_Lock", "ISO_Level3_Shift"];
const printable = (text: string | null) => !!text && /^\P{C}+$/u.test(text) && text.trim() !== "";

type RecoveryProps = Pick<PromptProps, "panel" | "conversation">;

export function RecoveryPrompt(props: RecoveryProps) {
  onCleanup(() => edit("clear"));
  return <RecoveryBox talk={props.conversation} entry={input(props)} />;
}

export function Prompt(props: PromptProps) {
  const style = (): Style => ({ direction: "column", align: props.align() });
  return (
    <view style={style}>
      <Avatar person={props.person} />
      <view class="mt-5 mb-4 text-[26px] font-semibold text-ink">{() => props.person()?.name ?? ""}</view>
      {props.entry(input(props))}
    </view>
  );
}

function input(props: RecoveryProps & Partial<Pick<PromptProps, "typing" | "awake" | "wake" | "sleep" | "subject">>): Entry {
  const { conversation } = props;
  const [text, setText] = createSignal("");
  const [revealed, setRevealed] = createSignal(false);
  const { offset, shake } = shaker();
  const subject = createMemo(() => `${props.awake?.()} ${props.subject?.()}`);
  createEffect(() => {
    subject();
    setText("");
    setRevealed(false);
  });
  followRecovery(conversation, shake);
  const [recoveryPaused, pauseRecovery] = createSignal(false);
  let recovering = false;
  createEffect(() => {
    const active = conversation.recovery();
    if (active === recovering) return;
    recovering = active;
    pauseRecovery(active && !!untrack(text));
    setText("");
    setRevealed(false);
    if (!active) edit("clear");
  });
  onCleanup(conversation.failures(shake));

  const submit = () => {
    if (conversation.busy()) return;
    if (recoveryPaused()) return pauseRecovery(false);
    if (conversation.recovery()) return edit("submit");
    conversation.submit(text());
    setText("");
    setRevealed(false);
  };
  const type = (typed: string) => {
    if (conversation.busy() || recoveryPaused() || props.typing?.() === false) return;
    conversation.quiet();
    if (conversation.recovery()) edit({ insert: typed });
    else setText(text() + typed);
  };

  const erase = () => {
    if (conversation.busy()) return;
    if (conversation.recovery()) edit("erase");
    else setText([...text()].slice(0, -1).join(""));
  };
  const clear = () => {
    pauseRecovery(false);
    if (conversation.recovery()) edit("clear");
    else setText("");
  };
  onCleanup(props.panel.bind({ insert: type, erase, submit }));

  onFreeKey((key) => {
    if (MODIFIERS.includes(key.key)) return;
    if (props.awake && !props.awake()) {
      if (key.key === "Escape") return;
      props.wake!();
      if (printable(key.text) && !key.ctrl && !key.alt && !key.logo) type(key.text!);
      return;
    }
    if (key.key === "Escape") {
      if (!props.sleep) return;
      clear();
      return props.sleep();
    }
    if (key.key === "Return" || key.key === "KP_Enter") return submit();
    if (key.key === "BackSpace") return key.ctrl ? clear() : erase();
    if (key.ctrl && key.key === "u") return clear();
    if (conversation.recovery() && !conversation.busy()) {
      if (key.key === "Tab" || key.key === "Right") return edit(key.shift ? "previous" : "next");
      if (key.key === "ISO_Left_Tab" || key.key === "Left") return edit("previous");
    }
    if (key.text && !key.ctrl && !key.alt && !key.logo && /^\P{C}+$/u.test(key.text)) type(key.text);
  });

  const focus = () => {
    pauseRecovery(false);
    props.panel.show();
  };
  return { shake, focus, text, revealed, recoveryPaused, offset, reveal: () => setRevealed(!revealed()), submit };
}
