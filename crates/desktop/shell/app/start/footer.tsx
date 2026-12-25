import { after, createSignal, symbol, tw, type Style } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { context } from "./pins/menu.tsx";
import { openSettings } from "../panels/quick/state.ts";
import { closeStart } from "./state.ts";
import { account } from "../feeds.ts";
import { run, ACTIONS } from "./launch.ts";
import { powerOpen, setPowerOpen } from "./state.ts";

const powerButton = tw("size-10 items-center justify-center rounded-[10px] hover:bg-hover active:bg-power-pressed");
const checkedPower = tw("size-10 items-center justify-center rounded-[10px] bg-power-checked hover:bg-power-checked active:bg-power-pressed");
const SWAP_MS = 167;
const rows = {
  account: {
    still: tw("grow flex items-center gap-3"),
    arriving: tw("grow flex items-center gap-3 starting:opacity-0 starting:-translate-x-4"),
    leaving: tw("absolute top-3 bottom-0 left-0 right-12 flex items-center gap-3 opacity-0 -translate-x-4 starting:opacity-100 starting:translate-x-0"),
  },
  actions: {
    still: tw("grow flex items-center gap-1"),
    arriving: tw("grow flex items-center gap-1 starting:opacity-0 starting:translate-x-4"),
    leaving: tw("absolute top-3 bottom-0 left-0 right-12 flex items-center gap-1 opacity-0 translate-x-4 starting:opacity-100 starting:translate-x-0"),
  },
};
const actionButton = tw("h-[34px] min-w-[72px] flex items-center justify-center gap-[7px] px-3 rounded-full hover:bg-action active:bg-action-pressed");

function Account(props: { style: Style }) {
  const menu = context(-3, () => [{ label: t("gust-account-settings"), run: () => { closeStart(); openSettings("accounts"); } }]);
  return (
    <view style={props.style} onMenu={menu.show}>
      {menu.view}
      {() => {
        const icon = account()?.icon;
        return icon ? (
          <image class="size-8 rounded-2xl" src={icon} fit="cover" />
        ) : (
          <image class="size-8 tint-ink" src={symbol("avatar-default")} fit="contain" />
        );
      }}
      <view class="text-[13px] text-ink">{() => account()?.name ?? ""}</view>
    </view>
  );
}

function Actions(props: { style: Style }) {
  return (
    <view style={props.style}>
      {ACTIONS.map(({ action, icon, label }) => (
        <view style={actionButton} onClick={() => run(action)}>
          <image class="size-4" src={symbol(icon)} fit="contain" tint={palette.ink} />
          <view class="text-xs font-medium text-ink">{() => t(label)}</view>
        </view>
      ))}
    </view>
  );
}

const [outgoing, setOutgoing] = createSignal<"account" | "actions" | null>(null);
let arrival: "still" | "arriving" = "still";
let clearOutgoing = () => {};

export function setPower(open: boolean) {
  if (powerOpen() === open) return;
  clearOutgoing();
  setOutgoing(open ? "account" : "actions");
  clearOutgoing = after(SWAP_MS, () => setOutgoing(null));
  arrival = "arriving";
  setPowerOpen(open);
}

export function Footer() {
  return (
    <view class="relative flex items-center gap-2 pt-3">
      {() => {
        const style = arrival;
        arrival = "still";
        return powerOpen() ? <Actions style={rows.actions[style]} /> : <Account style={rows.account[style]} />;
      }}
      {() => {
        const leavingRow = outgoing();
        if (leavingRow === "actions") return <Actions style={rows.actions.leaving} />;
        if (leavingRow === "account") return <Account style={rows.account.leaving} />;
        return null;
      }}
      <view style={() => (powerOpen() ? checkedPower : powerButton)} onClick={() => setPower(!powerOpen())}>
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
