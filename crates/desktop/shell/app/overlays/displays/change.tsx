import { createMemo, symbol } from "@lantharos/adler";
import { feed, outputs, post, type LayerPlace } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { Button, navigateChoices, type Choice } from "../choices.tsx";
import { countdown } from "../session/countdown.ts";

interface Change {
  display: string | null;
  seconds: number;
}

const change = feed<Change | null>("display-change");
const screen = createMemo(() => outputs().find((output) => output.name === change()?.display)?.id);

const place = (output?: number): LayerPlace => ({
  output,
  level: "overlay",
  anchor: ["top", "right", "bottom", "left"],
  width: 0,
  height: 0,
  exclusiveZone: -1,
  keyboard: "exclusive",
});

const answer = (keep: boolean) => post("display-change", keep);

function Dialog(props: { change: Change }) {
  const { left } = countdown(props.change.seconds, () => answer(false));
  const revert: Choice = { label: t("display-change-revert"), pick: () => answer(false) };
  const keep: Choice = { label: t("display-change-keep"), pick: () => answer(true) };
  const isFocused = navigateChoices(() => [revert, keep], 1, revert.pick);

  return (
    <view class="w-[458px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0">
      <view class="flex-col gap-2">
        <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
          <image class="size-[22px]" src={symbol("video-display")} fit="contain" tint={palette.ink} />
        </view>
        <view class="text-[19px] font-semibold text-ink">{t("display-change-title")}</view>
        <view class="text-sm text-muted">{() => t("display-change-countdown", { seconds: Math.max(0, Math.ceil(left())) })}</view>
      </view>
      <view class="flex gap-3">
        <Button choice={revert} focused={isFocused(0)} />
        <Button choice={keep} focused={isFocused(1)} />
      </view>
    </view>
  );
}

export function DisplayChange() {
  return () => {
    const found = change();
    return (
      found && (
        <layer class="w-full h-full items-center justify-center bg-lightbox starting:opacity-0" place={place(screen())}>
          <Dialog change={found} />
        </layer>
      )
    );
  };
}
