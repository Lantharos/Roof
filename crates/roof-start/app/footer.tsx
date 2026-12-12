import { symbol, tw } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";
import { account } from "./feeds.ts";
import { run } from "./launch.ts";
import { powerOpen, setConfirming, setPowerOpen, type SessionAction } from "./state.ts";

const ACTIONS: { action: SessionAction; icon: string; label: string; confirms: boolean }[] = [
  { action: "lock", icon: "system-lock-screen", label: "Lock", confirms: false },
  { action: "suspend", icon: "weather-clear-night", label: "Sleep", confirms: false },
  { action: "logout", icon: "system-log-out", label: "Sign out…", confirms: true },
  { action: "restart", icon: "system-reboot", label: "Restart…", confirms: true },
  { action: "poweroff", icon: "system-shutdown", label: "Power off…", confirms: true },
];

const powerButton = tw("size-10 items-center justify-center rounded-[10px] hover:bg-hover active:bg-power-pressed");
const checkedPower = tw("size-10 items-center justify-center rounded-[10px] bg-power-checked hover:bg-power-checked active:bg-power-pressed");
const actionButton = tw("h-[34px] min-w-[72px] flex items-center justify-center gap-[7px] px-3 rounded-full hover:bg-action active:bg-action-pressed");

function Account() {
  return (
    <view class="grow flex items-center gap-3">
      {() => {
        const icon = account()?.icon;
        return icon ? (
          <image class="size-8 rounded-2xl" src={icon} fit="cover" />
        ) : (
          <image class="size-8" src={symbol("avatar-default")} fit="contain" />
        );
      }}
      <view class="text-[13px] text-ink">{() => account()?.name ?? ""}</view>
    </view>
  );
}

function Actions() {
  return (
    <view class="grow flex items-center gap-1">
      {ACTIONS.map(({ action, icon, label, confirms }) => (
        <view style={actionButton} onClick={() => (confirms ? setConfirming(action) : run(action))}>
          <image class="size-4" src={symbol(icon)} fit="contain" tint={palette.ink} />
          <view class="text-xs font-medium text-ink">{label}</view>
        </view>
      ))}
    </view>
  );
}

export function Footer() {
  return (
    <view class="flex items-center gap-2 pt-3">
      {() => (powerOpen() ? <Actions /> : <Account />)}
      <view style={() => (powerOpen() ? checkedPower : powerButton)} onClick={() => setPowerOpen(!powerOpen())}>
        <image
          class="size-[18px]"
          src={() => symbol(powerOpen() ? "window-close" : "system-shutdown")}
          fit="contain"
          tint={palette.ink}
        />
      </view>
    </view>
  );
}
