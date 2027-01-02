import { after, createEffect, createMemo, createSignal, onCleanup, symbol, tw, type Accessor, type Key } from "@lantharos/adler";
import { controlToplevel, post, type Toplevel } from "@lantharos/adler/shell";

import { accent } from "../../../../../../app/look/accent.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { CLOSE_MS } from "./linger.ts";

const GAME_GRACE_MS = 60_000;

const card = tw("w-[420px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:scale-80 starting:opacity-0 ease-arrive");
const closingCard = { ...tw("w-[420px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep scale-80 opacity-0 ease-smooth"), settleDuration: CLOSE_MS };
const dim = tw("absolute inset-0 bg-frozen-dim starting:opacity-0");
const closingDim = { ...tw("absolute inset-0 bg-frozen-dim opacity-0 ease-smooth"), settleDuration: CLOSE_MS };
const button = tw("h-[39px] w-0 grow items-center justify-center rounded-full bg-button hover:bg-button-hover active:bg-button-pressed");
const forceQuit = {
  ...tw("h-[39px] w-0 grow items-center justify-center rounded-full"),
  background: accent.button,
  hover: { background: accent.buttonHover },
  pressed: { background: accent.buttonPressed },
};

export function frozenShown(window: Accessor<Toplevel>): Accessor<boolean> {
  const [shown, setShown] = createSignal(false);
  const state = createMemo(() => {
    const { notResponding, fullscreen, game } = window();
    if (!notResponding) return "responding";
    return fullscreen || game ? "grace" : "frozen";
  });
  createEffect(() => {
    const now = state();
    setShown(now === "frozen");
    if (now === "grace") onCleanup(after(GAME_GRACE_MS, () => setShown(true)));
  });
  return shown;
}

export interface FrozenProps {
  window: Accessor<Toplevel>;
  closing: () => boolean;
  take: (handler: (key: Key) => void) => void;
}

export function Frozen(props: FrozenProps) {
  const id = props.window().id;
  const wait = () => controlToplevel(id, "wait");
  const quit = () => controlToplevel(id, "forceQuit");
  const title = () => t("close-dialog-title", { appName: props.window().name || props.window().title });
  post("chime", { name: "dialog-warning" });
  props.take((key) => {
    if (key.key === "Escape") wait();
    if (key.key === "Return" || key.key === "KP_Enter") quit();
  });
  return (
    <view class="absolute inset-0 items-center justify-center">
      <view style={() => (props.closing() ? closingDim : dim)} />
      <view style={() => (props.closing() ? closingCard : card)}>
        <view class="flex-col gap-2">
          <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
            <image class="size-[22px]" src={symbol("dialog-warning")} fit="contain" tint={palette.ink} />
          </view>
          <view class="text-[19px] font-semibold text-ink">{title}</view>
          <view class="text-sm text-muted">{t("close-dialog-description")}</view>
        </view>
        <view class="flex gap-3">
          <view style={button} onClick={wait}>
            <view class="text-sm font-medium text-ink">{t("close-dialog-wait")}</view>
          </view>
          <view style={forceQuit} onClick={quit}>
            <view style={{ ...tw("text-sm font-semibold"), color: accent.onButton }}>{t("close-dialog-force-quit")}</view>
          </view>
        </view>
      </view>
    </view>
  );
}
