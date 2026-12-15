import { after, controlToplevel, createSignal, every, onCleanup, symbol, toplevels, tw } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";
import { batterySvg, BATTERY_WIDTH } from "../../../app/battery.ts";
import { closeStart } from "./start/state.ts";
import { center, NotificationCenter } from "./center/center.tsx";
import { Banners } from "./notifications/banners.tsx";
import { quick, QuickSettings } from "./quick/quick.tsx";
import type { Panel } from "./surfaces/panel.ts";
import { PrintIndicator } from "./printing/indicator.tsx";
import { PrintPanel } from "./printing/panel.tsx";
import { busy as printing } from "./printing/state.ts";
import { Layouts } from "./tray/layouts.tsx";
import { Tray } from "./tray/tray.tsx";
import { airplane, battery, bluetooth, desktop, network, sound, type Network, type Sound } from "./feeds.ts";

const MINUTE = 60_000;
const statusButton = tw("group h-10 flex items-center px-2 rounded-xl hover:bg-hover active:bg-pressed");
const statusOpen = tw("group h-10 flex items-center px-2 rounded-xl bg-pressed hover:bg-pressed active:bg-pressed");
const besidePrinting = tw("px-1.5");
const clockButton = tw("h-10 flex-col items-end justify-center px-2 rounded-xl hover:bg-hover active:bg-pressed");
const clockOpen = tw("h-10 flex-col items-end justify-center px-2 rounded-xl bg-pressed hover:bg-pressed active:bg-pressed");

function networkSymbol(state: Network | undefined): string {
  switch (state?.kind) {
    case "wired":
      return "network-wired";
    case "connecting":
      return "network-wireless-acquiring";
    case "wireless": {
      const strength = state.strength ?? 0;
      const level = strength > 80 ? "excellent" : strength > 55 ? "good" : strength > 30 ? "ok" : strength > 5 ? "weak" : "none";
      return `network-wireless-signal-${level}`;
    }
    default:
      return "network-offline";
  }
}

function soundSymbol(state: Sound | undefined): string {
  const percent = state?.percent ?? 0;
  if (!state?.present || state.muted || percent === 0) return "audio-volume-muted";
  if (percent > 100) return "audio-volume-overamplified";
  return percent < 34 ? "audio-volume-low" : percent < 67 ? "audio-volume-medium" : "audio-volume-high";
}

function Symbol(props: { name: () => string }) {
  return <image class="size-4" src={() => symbol(props.name())} fit="contain" tint={palette.ink} />;
}

const opened = (panel: Panel) => panel.shown() && !panel.leaving();

function Status() {
  return (
    <view style={() => ({ ...(opened(quick) ? statusOpen : statusButton), ...(printing() ? besidePrinting : {}) })} onClick={quick.toggle} onHover={quick.pointing}>
      <view class="flex items-center gap-3 group-active:squeeze">
        {() => airplane() && <Symbol name={() => "airplane-mode"} />}
        <Symbol name={() => networkSymbol(network())} />
        {() => bluetooth() && <Symbol name={() => "bluetooth-active"} />}
        <Symbol name={() => soundSymbol(sound())} />
        {() => {
          const state = battery();
          return state?.present && <image style={{ width: BATTERY_WIDTH, height: 16 }} src={() => batterySvg(state)} fit="contain" />;
        }}
      </view>
    </view>
  );
}

function minutes() {
  const [now, setNow] = createSignal(new Date());
  let stop = () => {};
  const start = after(MINUTE - (Date.now() % MINUTE), () => {
    setNow(new Date());
    stop = every(MINUTE, () => setNow(new Date()));
  });
  onCleanup(() => {
    start();
    stop();
  });
  return now;
}

function Clock() {
  const now = minutes();
  const date = () => now().toLocaleDateString(undefined, { month: "short", day: "numeric" });
  const time = () => now().toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit", hour12: desktop()?.twelveHour ?? false });
  return (
    <view style={() => (opened(center) ? clockOpen : clockButton)} onClick={center.toggle} onHover={center.pointing}>
      <view class="text-xs font-medium text-ink">{date}</view>
      <view class="text-xs font-medium text-ink">{time}</view>
    </view>
  );
}

let hidden: number[] = [];

function peek() {
  closeStart();
  const shown = toplevels().filter((window) => !window.minimized);
  if (shown.length > 0) {
    hidden = shown.map((window) => window.id);
    hidden.forEach((id) => controlToplevel(id, "minimize"));
  } else {
    hidden.forEach((id) => controlToplevel(id, "activate"));
    hidden = [];
  }
}

export function End() {
  return (
    <view class="h-full flex items-center">
      <view class="h-full flex items-center">
        <Layouts />
        <Tray />
        <PrintIndicator />
        <Status />
        <Clock />
        {() => center.shown() && <NotificationCenter />}
        {() => quick.shown() && <QuickSettings />}
        <PrintPanel />
        <Banners />
      </view>
      <view class="w-1 h-full" />
      <view class="w-2 h-full hover:bg-hover" onClick={peek} />
    </view>
  );
}
