import { symbol, tw, type Accessor, type Child, type Color } from "@lantharos/adler";

import { palette } from "../look/palette.ts";
import type { Conversation } from "./conversation.ts";
import { Field } from "./field.tsx";
import { FingerprintGlyph } from "./fingerprint-glyph.tsx";
import { describeFingerprint, isRetry, type Reading } from "./fingerprint.ts";
import { switchIcon, type Way } from "./words.ts";

const switchButton = tw("size-9 shrink-0 items-center justify-center rounded-full hover:bg-fill-12 active:bg-fill-16");

export interface MethodProps {
  conversation: Pick<Conversation, "busy" | "hint" | "secret" | "told" | "waiting">;
  ways: Accessor<Way[]>;
  way: Accessor<Way>;
  reading: Accessor<Reading | undefined>;
  text: Accessor<string>;
  revealed: Accessor<boolean>;
  offset: Accessor<number>;
  warning: Color;
  waitingIcon: number;
  custom?: () => Child;
  use: (way: Way) => void;
  focus?: () => void;
  reveal: () => void;
  submit: () => void;
}

/**
 * The way someone confirms it's them: the reader's ridges while the
 * fingerprint is asked for, what to do with a security key or smart card
 * while one is, and otherwise the field, with the other ways beside it.
 */
export function Method(props: MethodProps) {
  const { conversation } = props;
  const unavailable = () => props.reading()?.state === "unavailable";
  const Switches = (switches: { shown: Way }) => (
    <view class="flex items-center gap-1 shrink-0">
      {() =>
        props
          .ways()
          .filter((way) => way !== switches.shown || (way === "fingerprint" && unavailable()))
          .map((way) => (
            <view style={switchButton} onClick={() => props.use(way)}>
              <image class="size-[18px]" src={symbol(switchIcon(way))} fit="contain" tint={palette["ink-80"]} />
            </view>
          ))
      }
    </view>
  );
  const Beside = (beside: { picture: Child; hint: Accessor<string>; warned: Accessor<boolean>; shown: Way }) => (
    <view class="flex items-center gap-4 w-full starting:opacity-0">
      {beside.picture}
      <view class="grow" style={() => ({ fontSize: 14, fontWeight: 500, color: beside.warned() ? palette.ink : palette["ink-78"] })}>
        {beside.hint}
      </view>
      <Switches shown={beside.shown} />
    </view>
  );

  return () => {
    const waiting = conversation.waiting();
    const custom = props.custom?.();
    if (custom) {
      return (
        <view class="flex-col items-center w-full">
          {custom}
          <Switches shown={props.way()} />
        </view>
      );
    }
    if (props.way() === "fingerprint") {
      return (
        <Beside
          picture={<FingerprintGlyph state={() => props.reading()?.state ?? "idle"} size={52} />}
          hint={() => {
            const read = props.reading();
            return read ? describeFingerprint(read) : "";
          }}
          warned={() => {
            const state = props.reading()?.state ?? "";
            return state === "no-match" || isRetry(state);
          }}
          shown="fingerprint"
        />
      );
    }
    if (waiting) {
      const size = props.waitingIcon;
      return (
        <Beside
          picture={
            <view style={{ padding: [8, 8, 8, 8] }}>
              <image style={{ width: size, height: size }} src={symbol(waiting.icon)} fit="contain" tint={palette.ink} />
            </view>
          }
          hint={() => conversation.waiting()?.text ?? ""}
          warned={() => false}
          shown={props.way()}
        />
      );
    }
    return (
      <view class="flex-col gap-2.5 w-full">
        <view class="flex items-center gap-2 w-full">
          <Field
            text={props.text}
            hint={conversation.hint}
            secret={conversation.secret}
            revealed={props.revealed}
            waiting={conversation.busy}
            offset={props.offset}
            wide
            focus={props.focus}
            reveal={props.reveal}
            submit={props.submit}
          />
          <Switches shown={props.way()} />
        </view>
        {() => {
          const told = conversation.told();
          return told && <view style={{ fontSize: 13, fontWeight: 500, color: told.warning ? props.warning : palette["ink-80"] }}>{told.text}</view>;
        }}
      </view>
    );
  };
}
