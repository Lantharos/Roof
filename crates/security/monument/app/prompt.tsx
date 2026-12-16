import { createSignal, onKey, symbol, type Accessor, type Style } from "@lantharos/adler";

import { palette } from "../../../../app/palette.ts";
import type { Conversation } from "../../../../app/sign-in/conversation.ts";
import { Field } from "../../../../app/sign-in/field.tsx";
import { fingerprint, fingerprintTold } from "../../../../app/sign-in/fingerprint.ts";
import { shaker } from "../../../../app/sign-in/shake.ts";

const DROP = 40;

export interface Shown {
  name: string;
  icon: string | null;
}

export type Talk = Pick<Conversation, "busy" | "hint" | "secret" | "told" | "submit" | "quiet" | "failures">;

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

export interface PromptProps {
  person: Accessor<Shown | null | undefined>;
  conversation: Talk;
  awake: Accessor<boolean>;
  bottom: Accessor<number>;
  wake: () => void;
  sleep: () => void;
  confirmed: () => void;
}

const MODIFIERS = ["Shift_L", "Shift_R", "Control_L", "Control_R", "Alt_L", "Alt_R", "Super_L", "Super_R", "Caps_Lock", "Num_Lock", "ISO_Level3_Shift"];
const printable = (text: string | null) => !!text && /^\P{C}$/u.test(text) && text.trim() !== "";

export function Prompt(props: PromptProps) {
  const { conversation } = props;
  const [text, setText] = createSignal("");
  const [revealed, setRevealed] = createSignal(false);
  const { offset, shake } = shaker();
  conversation.failures(shake);
  fingerprint(props.confirmed, shake);

  const submit = () => {
    conversation.submit(text());
    setText("");
    setRevealed(false);
  };
  const type = (typed: string) => {
    if (conversation.busy()) return;
    setText(text() + typed);
    conversation.quiet();
  };

  onKey((key) => {
    if (MODIFIERS.includes(key.key)) return;
    if (!props.awake()) {
      if (key.key === "Escape") return;
      props.wake();
      if (printable(key.text) && !key.ctrl && !key.alt && !key.logo) type(key.text!);
      return;
    }
    if (key.key === "Escape") {
      setText("");
      return props.sleep();
    }
    if (key.key === "Return" || key.key === "KP_Enter") return submit();
    if (key.key === "BackSpace") return setText(key.ctrl ? "" : [...text()].slice(0, -1).join(""));
    if (key.ctrl && key.key === "u") return setText("");
    if (key.text && !key.ctrl && !key.alt && !key.logo && /^\P{C}+$/u.test(key.text)) type(key.text);
  });

  const style = (): Style => ({
    position: "absolute",
    inset: [null, 0, props.bottom(), 0],
    direction: "column",
    align: "center",
    opacity: props.awake() ? 1 : 0,
    y: props.awake() ? 0 : DROP,
    settle: "smooth",
  });
  return (
    <view style={style}>
      <Avatar person={props.person} />
      <view class="mt-5 mb-4 text-[26px] font-semibold text-ink">{() => props.person()?.name ?? ""}</view>
      <Field
        text={text}
        hint={conversation.hint}
        secret={conversation.secret}
        revealed={revealed}
        waiting={conversation.busy}
        offset={offset}
        reveal={() => setRevealed(!revealed())}
        submit={submit}
      />
      <view class="mt-2.5 min-h-5 items-center">
        {() => {
          const told = conversation.told() ?? fingerprintTold();
          return told && <view style={{ fontSize: 13, fontWeight: 500, color: told.warning ? palette.ink : palette["ink-80"] }}>{told.text}</view>;
        }}
      </view>
    </view>
  );
}
