import { createEffect, symbol, untrack, type Style } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";
import { Caret, textCursor } from "../../../../../app/controls/text-input.tsx";

import { accent } from "../../../../../app/look/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import type { Entry, Talk } from "./prompt.tsx";

interface Slot {
  shown: string;
  rest: string;
  invalid: boolean;
}

interface Key {
  slots: Slot[];
  current: number;
  count: number;
  unknown: number | null;
  submitted: boolean;
  valid: boolean | null;
  answer: string | null;
}

const key = feed<Key>("recovery") as () => Key | undefined;

export function edit(action: "clear" | "next" | "previous" | "erase" | "submit" | { insert: string } | { select: number }) {
  if (untrack(key)) post("recovery", action);
}

export function followRecovery(talk: Talk, shake: () => void) {
  createEffect(() => {
    const state = key();
    if (!state?.submitted) return;
    untrack(() => {
      if (!talk.recovery() || talk.busy()) return;
      if (!state.answer) return shake();
      talk.submit(state.answer);
      edit("clear");
    });
  });
}

function note(talk: Talk, entry: Entry) {
  if (talk.busy()) return "";
  if (entry.recoveryPaused()) return t("auth-recovery-start");
  const state = key();
  if (!state) return "";
  const { unknown, valid, count, submitted, slots } = state;
  if (unknown !== null) return t("auth-recovery-unknown", { number: unknown });
  if (valid === false) return t("auth-recovery-check");
  if (valid) return t("auth-recovery-ready");
  if (submitted) return t("auth-recovery-count", { count, total: slots.length });
  if (!count && talk.told()) return talk.told()!.text;
  return t("auth-recovery-hint");
}

export function RecoveryBox(props: { talk: Talk; entry: Entry }) {
  const { entry, talk } = props;
  const style = (): Style => ({
    width: 360,
    direction: "column",
    background: palette["fill-20"],
    borderWidth: 2,
    borderColor: accent.focus,
    radius: 20,
    padding: [8, 8, 8, 8],
    x: entry.offset(),
    opacity: talk.busy() ? 0.55 : 1,
    settle: "snappy",
  });
  const cell = (index: number) => {
    const slot = () => key()!.slots[index];
    const active = () => key()!.current === index;
    const select = () => {
      if (talk.busy()) return;
      edit({ select: index });
      entry.focus();
    };
    return (
      <view class="w-[114px] h-8 flex items-center rounded-[10px] overflow-hidden" style={() => ({
        background: slot().invalid ? palette["danger-wash"] : active() ? palette["fill-16"] : "#00000000",
      })} onHover={textCursor()} onClick={select}>
        <view class="w-7 pl-1.5 text-[13px] font-medium" style={() => ({
          color: slot().invalid ? palette["danger-ink"] : active() ? accent.focus : palette["ink-55"],
        })}>{`${index + 1}.`}</view>
        <view class="text-[14px] font-medium text-ink">{() => slot().shown}</view>
        {() => active() && !talk.busy() && !entry.recoveryPaused() && <Caret watch={() => slot().shown} />}
        <view class="text-[14px] font-medium text-ink-55">{() => slot().rest}</view>
      </view>
    );
  };
  return (
    <view class="flex-col w-[360px] gap-2">
      <view style={style}>
        {Array.from({ length: (untrack(key)?.slots.length ?? 0) / 3 }, (_, row) => (
          <view class="flex items-center">{[0, 1, 2].map((column) => cell(row * 3 + column))}</view>
        ))}
      </view>
      <view class="flex items-center min-h-8 gap-2">
        <view class="grow text-[13px] font-medium text-ink-80">{() => note(talk, entry)}</view>
        {() => key()?.valid && !talk.busy() && (
          <view class="size-8 rounded-full shrink-0 items-center justify-center bg-fill-16 hover:bg-fill-24" onClick={entry.submit}>
            <image class="size-4" src={symbol("go-next")} fit="contain" tint={palette.ink} />
          </view>
        )}
      </view>
    </view>
  );
}
