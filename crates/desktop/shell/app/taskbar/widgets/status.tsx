import { createMemo, symbol, tw, type Style } from "@lantharos/adler";

import { batterySvg, BATTERY_WIDTH } from "../../../../../../app/session/battery.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { TRAY_ICON_SIZE } from "../frame/size.ts";
import type { Slot } from "../dock/dock.tsx";
import { airplane, battery, desktop, bluetooth, network, sound, type Network, type Sound } from "../../feeds.ts";
import { vpn } from "../../panels/quick/state.ts";
import { quick } from "../../panels/frame/status.ts";
import { pullPanel } from "../../panels/frame/pull.ts";
import { opened } from "../../panels/frame/panel.ts";
import { usePanelsOn } from "../frame/anchors.ts";
import { statusHalo } from "../ink/scope.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { shownPage } from "../../start/search/access.ts";
import { buttonMenu } from "../menu.ts";
import { openSettings } from "../../panels/quick/state.ts";
import { focusable } from "../keyboard/focus.ts";

const hover = tw("group hover:bg-hover active:bg-pressed");
const open = tw("group bg-pressed hover:bg-pressed active:bg-pressed");
const focused = tw("group bg-focus hover:bg-focus active:bg-pressed");

function networkSymbol(state: Network | undefined): string {
  switch (state?.kind) {
    case "mobile":
      return "network-cellular";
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

function Symbol(props: { name: () => string; size: number }) {
  return <image style={{ width: props.size, height: props.size }} src={() => symbol(props.name())} fit="contain" tint={palette.ink} />;
}

export function StatusIcons(props: { vertical: boolean; gap: number; size: number; battery: boolean }) {
  const showBattery = createMemo(() => props.battery && !!battery()?.present);
  const showPercent = createMemo(() => showBattery() && !!desktop()?.taskbar.batteryPercentage);
  return (
    <view style={{ direction: props.vertical ? "column" : "row", align: "center", gap: props.gap, groupPressed: { squeeze: true } }}>
      {() => airplane() && <Symbol name={() => "airplane-mode"} size={props.size} />}
      {() => vpn()?.some(item => item.active) && <Symbol name={() => "network-vpn"} size={props.size} />}
      <Symbol name={() => networkSymbol(network())} size={props.size} />
      {() => bluetooth() && <Symbol name={() => "bluetooth-active"} size={props.size} />}
      <Symbol name={() => soundSymbol(sound())} size={props.size} />
      {() => showPercent() &&
        <view class="text-xs tabular-nums text-ink">{() => Math.round(battery()!.percent) + "%"}</view>}
      {() => showBattery() &&
        <image style={{ width: (BATTERY_WIDTH * props.size) / 16, height: props.size }} src={() => batterySvg(battery()!)} fit="contain" />}
    </view>
  );
}

export function Status(props: { slot: Slot; vertical: boolean }) {
  const { metrics } = props.slot;
  const menu = buttonMenu(props.slot, () => [
    { page: "network", label: t("taskbar-network-settings"), run: () => openSettings("network") },
    { page: "sound", label: t("volume-sound-settings"), run: () => openSettings("sound") },
  ].filter(item => shownPage(item.page)));
  const toggle = () => {
    usePanelsOn(props.slot.output);
    quick.toggle();
  };
  const keyed = focusable({ id: `${props.slot.output}:status`, output: props.slot.output, edge: props.slot.edge, order: props.slot.order, activate: toggle });
  const frame = (): Style => ({
    ...(opened(quick) ? open : keyed() ? focused : hover),
    ...statusHalo(props.slot.edge),
    align: "center",
    justify: "center",
    radius: metrics.buttonRadius,
    ...(props.vertical ? { width: metrics.button, padding: [8, 0, 8, 0] } : { height: metrics.button, padding: [0, metrics.padding, 0, metrics.padding] }),
  });
  return (
    <view popupTarget="status" style={frame} onMenu={menu.show} onClick={toggle} onDrag={pullPanel(props.slot, quick)}>
      {menu.view}
      <StatusIcons vertical={props.vertical} gap={props.vertical ? 10 : 12} size={TRAY_ICON_SIZE} battery />
    </view>
  );
}
