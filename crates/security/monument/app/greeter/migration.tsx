import { createSignal, onKey, post, symbol, tw, type Accessor } from "@lantharos/adler";

import { accent } from "../../../../../app/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import type { Conversation } from "../../../../../app/sign-in/conversation.ts";
import type { SignInPanel } from "../prompt/panel.tsx";
import { blackout } from "../shade.tsx";
import { RecoveryPrompt } from "../prompt/prompt.tsx";

const SAVE = "luft-migration:save:";
const MANAGED_SAVE = "luft-managed:save:";
const SPACE = "luft-migration:space:";
const TRUSTED_STARTUP = "Trusted startup recovery key: ";
const LATER = "later";
const screens = {
  personal: ["migration-personal-title", "migration-personal-detail", "continue"],
  "Confirm personal recovery key: ": ["migration-confirm-title", "migration-confirm-detail", null],
  "Check personal recovery key: ": ["migration-wrong-key-title", "migration-wrong-key-detail", null],
  "luft-migration:waiting": ["migration-waiting-title", "migration-waiting-detail", LATER],
  "luft-migration:encrypt": ["migration-encrypt-title", "migration-encrypt-detail", "continue"],
  [TRUSTED_STARTUP]: ["migration-personal-key-title", "trusted-startup-confirm-detail", null],
  "Your personal recovery key: ": ["migration-personal-key-title", "migration-confirm-detail", null],
  "luft-migration:prepare": ["migration-protect-title", "migration-protect-detail", "continue"],
  "Disk recovery key: ": ["migration-key-title", "migration-key-detail", null],
  "Check the disk recovery key: ": ["migration-wrong-key-title", "migration-wrong-key-detail", null],
  "luft-migration:power": ["migration-power-title", "migration-power-detail", "retry"],
  "luft-migration:admin": ["migration-admin-title", "migration-admin-detail", LATER],
  "luft-migration:offline": ["migration-offline-title", "migration-offline-detail", "retry"],
  [SPACE]: ["migration-space-title", "migration-space-detail", LATER],
  "luft-migration:update": ["migration-update-title", "migration-update-detail", "restart"],
  "luft-migration:failed": ["migration-failed-title", "migration-failed-detail", "retry"],
  "luft-migration:restart": ["migration-restart-title", "migration-restart-detail", null],
} as const;

type Screen = keyof typeof screens;

export function migration(talk: Conversation) {
  const [screen, show] = createSignal<Screen | null>(null);
  const [words, setWords] = createSignal<string[]>([]);
  const [missing, setMissing] = createSignal(0);
  const [managed, setManaged] = createSignal(false);
  const [unattended, setUnattended] = createSignal(false);
  const clear = () => {
    setWords([]);
    setManaged(false);
    setUnattended(false);
    show(null);
  };
  talk.heard((reply) => {
    if (reply.kind === "question") {
      const { text } = reply;
      const prefix = [SAVE, MANAGED_SAVE, SPACE].find((start) => text.startsWith(start));
      const rest = text.slice(prefix?.length ?? 0);
      setWords(prefix && prefix !== SPACE ? rest.split(" ") : []);
      if (prefix === SPACE) setMissing(Number(rest));
      if (prefix === MANAGED_SAVE || text === TRUSTED_STARTUP) setManaged(true);
      show(prefix === SPACE ? SPACE : prefix ? "personal" : Object.hasOwn(screens, text) ? (text as Screen) : null);
      if (text === "luft-migration:restart") restart();
    }
    if (reply.kind === "failed" || reply.kind === "success") clear();
  });
  return {
    screen,
    words,
    missing,
    clear,
    /** Whether a recovery key is being written down or typed. */
    keyed: () => screen() !== null && (words().length > 0 || talk.recovery()),
    /** Nobody is at the computer, so signing in takes the password again. */
    unattend: () => setUnattended(screen() !== null),
    postponable: () => !managed() && !unattended(),
    postpone() {
      clear();
      talk.submit(LATER);
    },
  };
}

const restart = () => blackout(() => post("power", "restart"));

const labels = { later: "migration-later", continue: "migration-continue", retry: "migration-retry", restart: "greeter-restart" };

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

interface Props {
  upgrade: ReturnType<typeof migration>;
  talk: Conversation;
  panel: SignInPanel;
  back: () => void;
}

export function Migration({ upgrade, talk, panel, back }: Props) {
  const { screen, words } = upgrade;
  const step = () => {
    const key = screen();
    return key ? screens[key] : null;
  };
  const restarting = () => screen() === "luft-migration:restart";
  const working = () => restarting() || talk.busy();
  const action = () => {
    const main = step()?.[2] ?? null;
    return main === LATER && !upgrade.postponable() ? null : main;
  };
  const advance = () => {
    const main = action();
    if (working() || !main) return;
    if (main === LATER) return upgrade.postpone();
    if (main === "restart") return restart();
    talk.submit(main);
  };
  onKey(({ key }) => {
    if (talk.recovery() || working()) return;
    if (key === "Return" || key === "KP_Enter" || key === "space") advance();
    if (key === "Escape" && !words().length) back();
  });
  return (
    <view class="w-full h-full flex-col items-center justify-center px-6">
      <view class="flex-col items-center starting:opacity-0 ease-smooth">
        <image class="size-14 mb-5" src={() => symbol(talk.recovery() ? "key-round" : "system-lock-screen")} fit="contain" tint={palette.ink} />
        <view class="text-[28px] font-semibold text-ink">{() => {
          const current = step();
          return current ? t(current[0], { amount: upgrade.missing() }) : "";
        }}</view>
        <view class="mt-2 mb-6 max-w-[560px] text-[15px] text-center font-medium text-ink-80">{() => {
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
          if (talk.recovery()) return <RecoveryPrompt panel={panel} conversation={talk} />;
          const main = action();
          if (!main) return null;
          return (
            <view style={button} onClick={advance}>
              <view style={{ ...tw("text-[15px] font-semibold"), color: accent.onButton }}>{t(labels[main])}</view>
            </view>
          );
        }}
        {() => !working() && step() && (
          <view class="flex-row mt-3 gap-1">
            {upgrade.postponable() && action() !== LATER && <Quiet text={t("migration-later")} run={upgrade.postpone} />}
            <Quiet text={t("migration-back")} run={back} />
          </view>
        )}
      </view>
    </view>
  );
}
