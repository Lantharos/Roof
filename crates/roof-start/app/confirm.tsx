import { tw } from "@lantharos/adler";

import { run } from "./launch.ts";
import { setConfirming, type SessionAction } from "./state.ts";

const QUESTIONS: Partial<Record<SessionAction, { title: string; verb: string }>> = {
  logout: { title: "Sign out now?", verb: "Sign out" },
  restart: { title: "Restart now?", verb: "Restart" },
  poweroff: { title: "Power off now?", verb: "Power off" },
};

const quiet = tw("h-9 grow items-center justify-center rounded-full bg-hover hover:bg-plate active:bg-tile-pressed");
const strong = tw("h-9 grow items-center justify-center rounded-full bg-ink hover:bg-ink/90 active:bg-ink/80");

export function Confirm(props: { action: SessionAction }) {
  const question = QUESTIONS[props.action]!;
  return (
    <view class="w-full h-full items-center justify-center bg-scrim" onClick={() => setConfirming(null)}>
      <view class="w-[320px] flex-col gap-5 p-5 rounded-3xl glass bg-glass-deep" onClick={() => {}}>
        <view class="text-base font-semibold text-ink">{question.title}</view>
        <view class="flex gap-2">
          <view style={quiet} onClick={() => setConfirming(null)}>
            <view class="text-[13px] font-medium text-ink">Cancel</view>
          </view>
          <view style={strong} onClick={() => run(props.action)}>
            <view class="text-[13px] font-medium text-paper">{question.verb}</view>
          </view>
        </view>
      </view>
    </view>
  );
}
