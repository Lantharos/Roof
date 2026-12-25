import { createSignal, onKey, post, symbol, tw, type Accessor } from "@lantharos/adler";

import { accent } from "../../../../../app/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import type { Conversation } from "../../../../../app/sign-in/conversation.ts";
import type { SignInPanel } from "../prompt/panel.tsx";
import { blackout } from "../shade.tsx";
import { RecoveryPrompt } from "../prompt/prompt.tsx";

const save = "luft-migration:save:";
const screens = {
  personal: ["migration-personal-title", "migration-personal-detail", "continue"],
  "Confirm personal recovery key: ": ["migration-confirm-title", "migration-confirm-detail", null],
  "Check personal recovery key: ": ["migration-wrong-key-title", "migration-wrong-key-detail", null],
  "luft-migration:waiting": ["migration-waiting-title", "migration-waiting-detail", "back"],
  "luft-migration:encrypt": ["migration-encrypt-title", "migration-encrypt-detail", "continue"],
  "Trusted startup recovery key: ": ["migration-personal-key-title", "trusted-startup-confirm-detail", null],
  "Your personal recovery key: ": ["migration-personal-key-title", "migration-confirm-detail", null],
  "luft-migration:prepare": ["migration-protect-title", "migration-protect-detail", "continue"],
  "Disk recovery key: ": ["migration-key-title", "migration-key-detail", null],
  "Check the disk recovery key: ": ["migration-wrong-key-title", "migration-wrong-key-detail", null],
  "luft-migration:power": ["migration-power-title", "migration-power-detail", "retry"],
  "luft-migration:admin": ["migration-admin-title", "migration-admin-detail", "back"],
  "luft-migration:failed": ["migration-failed-title", "migration-failed-detail", "retry"],
  "luft-migration:restart": ["migration-restart-title", "migration-restart-detail", null],
} as const;

type Screen = keyof typeof screens;

export function migration(talk: Conversation) {
  const [screen, show] = createSignal<Screen | null>(null);
  const [words, setWords] = createSignal<string[]>([]);
  const clear = () => {
    setWords([]);
    show(null);
  };
  talk.heard((reply) => {
    if (reply.kind === "question") {
      const personal = reply.text.startsWith(save);
      setWords(personal ? reply.text.slice(save.length).split(" ") : []);
      show(personal ? "personal" : Object.hasOwn(screens, reply.text) ? reply.text as Screen : null);
      if (reply.text === "luft-migration:restart") blackout(() => post("power", "restart"));
    }
    if (reply.kind === "failed" || reply.kind === "success") clear();
  });
  return { screen, words, clear };
}

const labels = { back: "migration-back", continue: "migration-continue", retry: "migration-retry" };

const button = {
  ...tw("h-11 min-w-[168px] px-7 items-center justify-center rounded-full"),
  background: accent.button,
  hover: { background: accent.buttonHover },
  pressed: { background: accent.buttonPressed },
};

interface Props {
  screen: Accessor<Screen | null>;
  words: Accessor<string[]>;
  talk: Conversation;
  panel: SignInPanel;
  back: () => void;
}

export function Migration({ screen, words, talk, panel, back }: Props) {
  const step = () => {
    const key = screen();
    return key ? screens[key] : null;
  };
  const restarting = () => screen() === "luft-migration:restart";
  const working = () => restarting() || talk.busy();
  const advance = () => {
    const action = step()?.[2];
    if (working() || !action) return;
    if (action === "back") return back();
    talk.submit(action);
  };
  onKey(({ key }) => {
    if (talk.recovery() || working()) return;
    if (key === "Return" || key === "KP_Enter" || key === "space") advance();
    if (key === "Escape") back();
  });
  return (
    <view class="w-full h-full flex-col items-center justify-center px-6">
      <view class="flex-col items-center starting:opacity-0 ease-smooth">
        <image class="size-14 mb-5" src={() => symbol(talk.recovery() ? "key-round" : "system-lock-screen")} fit="contain" tint={palette.ink} />
        <view class="text-[28px] font-semibold text-ink">{() => {
          const current = step();
          return current ? t(current[0]) : "";
        }}</view>
        <view class="mt-2 mb-6 text-[15px] font-medium text-ink-80">{() => {
          const current = step();
          return current ? t(current[1]) : "";
        }}</view>
        {() => !working() && words().length === 12 && (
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
        )}
        {() => {
          if (working()) {
            return (
              <view class="h-11 items-center justify-center text-[15px] font-medium text-ink">
                {() => t(restarting() ? "migration-restarting" : "migration-preparing")}
              </view>
            );
          }
          if (talk.recovery()) return <RecoveryPrompt panel={panel} conversation={talk} sleep={back} />;
          const action = step()?.[2];
          if (!action) return null;
          return (
            <view style={button} onClick={advance}>
              <view style={{ ...tw("text-[15px] font-semibold"), color: accent.onButton }}>{t(labels[action])}</view>
            </view>
          );
        }}
        {() => {
          const current = step();
          return !working() && current && current[2] !== "back" && (
            <view class="mt-3 h-9 px-4 items-center justify-center rounded-full hover:bg-fill-12 active:bg-fill-16" onClick={back}>
              <view class="text-sm font-medium text-ink">{t("migration-back")}</view>
            </view>
          );
        }}
      </view>
    </view>
  );
}
