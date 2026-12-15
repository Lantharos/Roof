import { symbol, type Accessor, type Child, type Color, type Style } from "@lantharos/adler";

import { palette } from "../palette.ts";
import type { Conversation } from "./conversation.ts";
import { Field } from "./field.tsx";
import { FingerprintGlyph } from "./fingerprint-glyph.tsx";
import { describeFingerprint, isRetry, type Reading } from "./fingerprint.ts";
import { switchLabel, type Way } from "./words.ts";

const quiet: Style = { padding: [4, 0, 4, 0], fontSize: 13, fontWeight: 500, color: palette.ink, opacity: 0.6, hover: { opacity: 0.92 } };

export interface MethodProps {
  conversation: Conversation;
  ways: Accessor<Way[]>;
  way: Accessor<Way>;
  reading: Accessor<Reading | undefined>;
  text: Accessor<string>;
  revealed: Accessor<boolean>;
  offset: Accessor<number>;
  warning: Color;
  waitingIcon: number;
  use: (way: Way) => void;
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
  const Switches = (switches: { shown: Way; column?: boolean }) => (
    <view style={{ direction: switches.column ? "column" : "row", gap: switches.column ? 0 : 14, align: "start" }}>
      {() =>
        props
          .ways()
          .filter((way) => way !== switches.shown || (way === "fingerprint" && unavailable()))
          .map((way) => (
            <view style={quiet} onClick={() => props.use(way)}>
              {switchLabel(way, unavailable())}
            </view>
          ))
      }
    </view>
  );
  const Beside = (beside: { picture: Child; hint: Accessor<string>; warned: Accessor<boolean>; shown: Way }) => (
    <view class="flex items-center gap-4 starting:opacity-0">
      {beside.picture}
      <view class="flex-col">
        <view style={() => ({ fontSize: 14, fontWeight: 500, color: beside.warned() ? palette.ink : palette["ink-78"] })}>{beside.hint}</view>
        <Switches shown={beside.shown} column />
      </view>
    </view>
  );

  return () => {
    const waiting = conversation.waiting();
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
        <Field
          text={props.text}
          hint={conversation.hint}
          secret={conversation.secret}
          revealed={props.revealed}
          waiting={conversation.busy}
          offset={props.offset}
          wide
          reveal={props.reveal}
          submit={props.submit}
        />
        <view class="flex items-center gap-3.5 min-h-5">
          {() => {
            const told = conversation.told();
            return told && <view style={{ fontSize: 13, fontWeight: 500, color: told.warning ? props.warning : palette["ink-80"] }}>{told.text}</view>;
          }}
          <Switches shown={props.way()} />
        </view>
      </view>
    );
  };
}
