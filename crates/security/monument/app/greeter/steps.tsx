import { createMemo, createSignal, symbol, tw, type Accessor } from "@lantharos/adler";

import { accent } from "../../../../../app/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import type { Conversation } from "../../../../../app/sign-in/conversation.ts";
import { onFreeKey } from "../keys.ts";
import type { SignInPanel } from "../prompt/panel.tsx";
import { RecoveryPrompt } from "../prompt/prompt.tsx";

const STEP = /^luft-\w+:|.+ recovery key: $/;
const SAVE = /^luft-\w+:save:(.*)$/;
const CONFIRM = "Confirm personal recovery key: ";
const CHECK = "Check personal recovery key: ";
const TRUSTED_STARTUP = "Trusted startup recovery key: ";
const SETTLE_MS = 500;

export interface Action {
  label: string;
  run: () => void;
}

/** What someone does on the way to their desktop, on the whole screen. */
export interface Step {
  title: string;
  detail: string;
  amount?: number;
  names?: string;
  main?: Action;
  other?: Action;
  /** What is under way once they went on. */
  busy?: string;
  /** How much of that is done, in percent. */
  done?: number;
  /** There is nothing to do but wait. */
  waiting?: boolean;
}

/** Steps that aren't about someone's own recovery key, by the question they answer. */
export type Further = (talk: Conversation, asked: Accessor<string | null>) => () => Step | null;

export function steps(talk: Conversation, further: Further) {
  const [asked, setAsked] = createSignal<string | null>(null);
  const [words, setWords] = createSignal<string[]>([]);
  const [reading, setReading] = createSignal(false);
  const others = further(talk, asked);
  let opened = 0;
  const read = (shown: boolean) => {
    opened = Date.now();
    setReading(shown);
  };
  const review = { label: "recovery-words", run: () => read(true) };
  const step = createMemo((): Step | null => {
    if (reading()) {
      return {
        title: "recovery-save-title",
        detail: "recovery-save-detail",
        main: { label: "step-continue", run: () => (talk.recovery() ? read(false) : talk.submit("continue")) },
      };
    }
    const question = asked();
    const busy = "recovery-checking";
    if (question === TRUSTED_STARTUP) return { title: "recovery-enter-title", detail: "recovery-startup-detail", busy };
    if (words().length > 0 && question === CONFIRM) return { title: "recovery-copy-title", detail: "recovery-copy-detail", other: review, busy };
    if (words().length > 0 && question === CHECK) return { title: "recovery-wrong-title", detail: "recovery-wrong-detail", other: review, busy };
    return others();
  });
  const clear = () => {
    setWords([]);
    setReading(false);
    setAsked(null);
  };
  talk.heard((reply) => {
    if (reply.kind === "question") {
      const saved = SAVE.exec(reply.text)?.[1];
      if (saved) setWords(saved.split(" "));
      else if (reply.text !== CONFIRM && reply.text !== CHECK) setWords([]);
      setAsked(STEP.test(reply.text) ? reply.text : null);
      read(!!saved);
    }
    if (reply.kind === "failed" || reply.kind === "success") clear();
  });
  return {
    step,
    words,
    reading,
    clear,
    /** Whether the step has been up long enough for a press to be meant for it. */
    settled: () => Date.now() - opened >= SETTLE_MS,
    typing: () => talk.recovery() && !reading(),
    /** Whether a recovery key is being written down or typed. */
    keyed: () => step() !== null && (words().length > 0 || talk.recovery()),
  };
}

const button = {
  ...tw("h-11 min-w-[168px] px-7 items-center justify-center rounded-full"),
  background: accent.button,
  hover: { background: accent.buttonHover },
  pressed: { background: accent.buttonPressed },
};

function Quiet({ text, run }: { text: string; run: () => void }) {
  return (
    <view class="h-9 px-4 items-center justify-center rounded-full hover:bg-fill-12 active:bg-fill-16" onClick={run}>
      <view class="text-sm font-medium text-ink">{text}</view>
    </view>
  );
}

function Words({ words }: { words: Accessor<string[]> }) {
  return (
    <view class="flex-row mb-7">
      {[0, 1, 2].map((column) => (
        <view class="flex-col mx-4">
          {[0, 3, 6, 9].map((start) => (
            <view class="flex-row h-9 items-center">
              <view class="w-8 text-[15px] text-ink-60">{start + column + 1}.</view>
              <view class="text-[19px] font-semibold text-ink">{words()[start + column]}</view>
            </view>
          ))}
        </view>
      ))}
    </view>
  );
}

interface Props {
  steps: ReturnType<typeof steps>;
  talk: Conversation;
  panel: SignInPanel;
  back: () => void;
}

export function Steps({ steps, talk, panel, back }: Props) {
  const { step, words, reading, typing } = steps;
  const working = createMemo(() => !!step()?.waiting || talk.busy());
  const advance = () => {
    if (!working() && steps.settled()) step()?.main?.run();
  };
  onFreeKey(({ key, repeat }) => {
    if (repeat || typing() || working()) return;
    if (key === "Return" || key === "KP_Enter" || key === "space") advance();
    if (key === "Escape" && !reading()) back();
  });
  return (
    <view class="w-full h-full flex-col items-center justify-center px-6">
      <view class="flex-col items-center starting:opacity-0 ease-smooth">
        <image class="size-14 mb-5" src={() => symbol(typing() ? "key-round" : "system-lock-screen")} fit="contain" tint={palette.ink} />
        <view class="text-[28px] font-semibold text-ink">{() => {
          const shown = step();
          return shown ? t(shown.title, { amount: shown.amount ?? 0 }) : "";
        }}</view>
        <view class="mt-2 mb-6 max-w-[560px] text-[15px] text-center font-medium text-ink-80">{() => {
          const shown = step();
          return shown ? t(shown.detail, { names: shown.names ?? "" }) : "";
        }}</view>
        {() => !working() && reading() && <Words words={words} />}
        {() => {
          if (working()) {
            const shown = step();
            return <view class="h-11 items-center justify-center text-[15px] font-medium text-ink">{shown?.busy ? t(shown.busy, { percent: shown.done ?? 0 }) : ""}</view>;
          }
          if (typing()) return <RecoveryPrompt panel={panel} conversation={talk} />;
          const main = step()?.main;
          if (!main) return null;
          return (
            <view style={button} onClick={advance}>
              <view style={{ ...tw("text-[15px] font-semibold"), color: accent.onButton }}>{t(main.label)}</view>
            </view>
          );
        }}
        {() => {
          const shown = step();
          return !working() && shown && (
            <view class="flex-row mt-3 gap-1">
              {shown.other && <Quiet text={t(shown.other.label)} run={shown.other.run} />}
              <Quiet text={t("step-back")} run={back} />
            </view>
          );
        }}
      </view>
    </view>
  );
}
