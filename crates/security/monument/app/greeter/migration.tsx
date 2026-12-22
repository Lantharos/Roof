import { createSignal, onKey, post, symbol, tw, type Accessor } from "@lantharos/adler";

import { accent } from "../../../../../app/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import type { Conversation } from "../../../../../app/sign-in/conversation.ts";
import type { SignInPanel } from "../panel.tsx";
import { blackout } from "../shade.tsx";
import { RecoveryPrompt } from "../prompt.tsx";

const screens = {
  "luft-migration:prepare": ["migration-protect-title", "migration-protect-detail", "continue"],
  "Disk recovery key: ": ["migration-key-title", "migration-key-detail", null],
  "Check the disk recovery key: ": ["migration-wrong-key-title", "migration-wrong-key-detail", null],
  "luft-migration:power": ["migration-power-title", "migration-power-detail", "retry"],
  "luft-migration:admin": ["migration-admin-title", "migration-admin-detail", "back"],
  "luft-migration:failed": ["migration-failed-title", "migration-failed-detail", "retry"],
  "luft-migration:restart": ["migration-restart-title", "migration-restart-detail", "restart"],
} as const;

type Screen = keyof typeof screens;

export function migration(talk: Conversation) {
  const [screen, show] = createSignal<Screen | null>(null);
  talk.heard((reply) => {
    if (reply.kind === "question") show(Object.hasOwn(screens, reply.text) ? reply.text as Screen : null);
    if (reply.kind === "failed" || reply.kind === "success") show(null);
  });
  return { screen, clear: () => show(null) };
}

const labels = { back: "migration-back", continue: "migration-continue", retry: "migration-retry", restart: "migration-restart" };

const button = {
  ...tw("h-11 min-w-[168px] px-7 items-center justify-center rounded-full"),
  background: accent.button,
  hover: { background: accent.buttonHover },
  pressed: { background: accent.buttonPressed },
};

interface Props {
  screen: Accessor<Screen | null>;
  talk: Conversation;
  panel: SignInPanel;
  back: () => void;
}

export function Migration({ screen, talk, panel, back }: Props) {
  const step = () => {
    const key = screen();
    return key ? screens[key] : null;
  };
  const [restarting, restart] = createSignal(false);
  const working = () => restarting() || talk.busy();
  const advance = () => {
    const action = step()?.[2];
    if (working() || !action) return;
    if (action === "back") return back();
    if (action === "restart") {
      restart(true);
      return blackout(() => post("power", "restart"));
    }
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
