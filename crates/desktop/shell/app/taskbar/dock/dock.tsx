import { For, createMemo, controlToplevel, createSignal, launch, post, symbol, tw, type Files, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../app/accent.ts";
import { palette } from "../../../../../../app/palette.ts";
import type { Edge } from "../frame/model.ts";
import type { Metrics } from "../frame/layout.ts";
import { usePanelsOn } from "../frame/anchors.ts";
import { Attention, Badge, launcherEntry, Progress, startsAttention } from "./indicators.tsx";
import { focusable } from "../keyboard/focus.ts";
import { Previews, previewsFor } from "../previews/previews.tsx";
import { desktop } from "../../feeds.ts";
import { alertingApps, focusAlerting } from "../../overlays/alerts/alerting.ts";
import { bare, groups, type Group } from "./groups.ts";
import { appEntries } from "../../start/pins/menu.tsx";
import { entryFile } from "../../start/launch.ts";
import { contextMenu } from "../../panels/quick/anchor.tsx";
import { closePreviews } from "../previews/state.ts";
import { type dockSize, MoreApps, split } from "./overflow.tsx";
import { pinDrop } from "./pins.ts";
import { lifted } from "./launches.ts";
import { MARK_PARTS, markPart, type MarkPart } from "./mark.ts";
import { pullPanel } from "../../panels/frame/pull.ts";
import { preparePull, toggleStart } from "../../start/start.tsx";
import { closeStart, start, startLeaving, startShown } from "../../start/state.ts";

const DOT = 4;
const DOT_GAP = 3;
const MOST_DOTS = 4;
const LIFT = 6;

const button = tw("group relative hover:bg-hover active:bg-pressed");
const focusedButton = tw("group relative bg-focus hover:bg-focus active:bg-pressed");
const squeeze = tw("group-active:squeeze");
const HOVER_LIFT = 4;
const hop = { settle: "thrown" as const };
const plate = { ...tw("absolute inset-0 bg-plate"), layoutId: "plate" };
const dropping = tw("absolute inset-0 bg-hover");
const startButton = tw("group items-center justify-center hover:bg-hover active:bg-pressed");
const startButtonFocused = tw("group items-center justify-center bg-focus hover:bg-focus active:bg-pressed");
const startButtonOpen = tw("group items-center justify-center bg-pressed hover:bg-pressed active:bg-pressed");
const markParts: Record<MarkPart, Style> = {
  topLeft: tw("absolute inset-0 ease-release group-hover:-translate-x-[1.2px] group-hover:-translate-y-[1.2px] group-active:translate-x-[1.4px] group-active:translate-y-[1.4px]"),
  swoosh: tw("absolute inset-0 ease-release delay-[30ms] origin-[77.88%_22.12%] group-hover:translate-x-[1.2px] group-hover:-translate-y-[1.2px] group-hover:-rotate-[14deg] group-active:-translate-x-[1.4px] group-active:translate-y-[1.4px]"),
  bottomRight: tw("absolute inset-0 ease-release delay-[60ms] group-hover:translate-x-[1.2px] group-hover:translate-y-[1.2px] group-active:-translate-x-[1.4px] group-active:-translate-y-[1.4px]"),
  bottomLeft: tw("absolute inset-0 ease-release delay-[90ms] group-hover:-translate-x-[1.2px] group-hover:translate-y-[1.2px] group-active:translate-x-[1.4px] group-active:-translate-y-[1.4px]"),
};

export interface Slot {
  output: number;
  edge: Edge;
  metrics: Metrics;
  order: number[];
  dock?: ReturnType<typeof dockSize>;
  island?: boolean;
}

const vertical = (edge: Edge) => edge === "left" || edge === "right";
const outward = (edge: Edge) => (edge === "bottom" || edge === "right" ? 1 : -1);

function activate(group: Group, preview: () => void) {
  closeStart();
  const { windows } = group;
  const alerting = alertingApps().find((id) => bare(id) === group.key);
  if (windows.length === 0) return alerting ? focusAlerting(alerting) : launch(group.app.id);
  if (windows.length > 1) return preview();
  closePreviews();
  controlToplevel(windows[0]!.id, windows[0]!.activated ? "minimize" : "activate");
}

function openFiles(group: Group, slot: Slot, hover: (over: boolean) => void): Files {
  return {
    hover,
    drop: (uris, x, y) => {
      if (pinDrop(uris, group.key, (vertical(slot.edge) ? y : x) > slot.metrics.button / 2)) return;
      if (!group.app.opensFiles) return post("send-drop", uris);
      closeStart();
      launch(group.app.id, uris);
    },
  };
}

function Dots(props: { group: Group; focused: boolean; slot: Slot }) {
  const { button: size } = props.slot.metrics;
  const across = vertical(props.slot.edge);
  const count = Math.min(MOST_DOTS, props.group.windows.length);
  const length = props.focused ? Math.min(DOT * 3, Math.floor((size - 8 - (count - 1) * DOT_GAP) / Math.max(1, count))) : DOT;
  const dot = { width: across ? DOT : length, height: across ? length : DOT, radius: 2, background: props.focused ? accent.primary : palette.dot };
  const edge: Style = {
    position: "absolute",
    inset: outward(props.slot.edge) > 0 ? (across ? [0, 0, 0, null] : [null, 0, 0, 0]) : across ? [0, null, 0, 0] : [0, 0, null, 0],
    direction: across ? "column" : "row",
    align: "center",
    justify: "center",
    gap: DOT_GAP,
  };
  return (
    <view style={edge}>
      {Array.from({ length: count }, () => (
        <view style={dot} />
      ))}
    </view>
  );
}

function AppButton(props: { group: Group; slot: Slot; index: number }) {
  const { group, slot } = props;
  const { button: size, icon: iconSize, buttonRadius } = slot.metrics;
  const focused = group.windows.some((window) => window.activated);
  const settings = desktop()?.taskbar;
  const entry = () => launcherEntry(group.key);
  const urgent = createMemo(() => group.windows.some((window) => window.urgent) || entry()?.urgent === true);
  const progress = createMemo(() => {
    const shown = entry();
    return shown?.progressVisible ? shown.progress : undefined;
  });
  const count = createMemo(() => {
    const shown = entry();
    return settings?.badges !== false && shown?.countVisible && shown.count > 0 ? shown.count : 0;
  });
  const source = group.app.icon || group.windows.find((window) => window.windowIcon)?.windowIcon;
  const [over, setOver] = createSignal(false);
  const rounded = (style: Style): Style => ({ ...style, radius: buttonRadius });
  const nudge = -outward(slot.edge);
  const centred: Style = {
    position: "absolute",
    inset: [(size - iconSize) / 2 + (vertical(slot.edge) ? 0 : nudge), null, null, (size - iconSize) / 2 + (vertical(slot.edge) ? nudge : 0)],
  };
  const toward = (distance: number) => (vertical(slot.edge) ? { x: -outward(slot.edge) * distance } : { y: -outward(slot.edge) * distance });
  const lift = toward(LIFT);
  const icon: Style = { ...squeeze, groupHover: toward(HOVER_LIFT), width: iconSize, height: iconSize };
  const previews = previewsFor(group, slot);
  const menu = contextMenu(() => appEntries(group.app, false, group.windows), closePreviews);
  const click = () => activate(group, previews.openNow);
  const keyed = focusable({ id: `${slot.output}:app:${group.key}`, output: slot.output, order: [...slot.order, props.index], activate: click, open: previews.openNow });
  return (
    <view
      style={() => rounded({ ...(keyed() ? focusedButton : button), width: size, height: size })}
      represents={group.windows.map((window) => window.id)}
      onClick={click}
      onMenu={menu.show}
      givesFiles={settings?.showPinned ? entryFile(group.app) : undefined}
      onHover={previews.hover}
      onFiles={openFiles(group, slot, setOver)}
    >
      {() => over() && <view style={rounded(dropping)} />}
      {() => {
        const attending = urgent();
        const flash = startsAttention(group.key, attending) && settings?.flash !== false;
        return attending && <Attention flash={flash} radius={buttonRadius} />;
      }}
      {focused && <view style={rounded(plate)} />}
      <view style={() => ({ ...centred, ...hop, ...(lifted().includes(group.key) ? lift : {}) })}>
        {source ? (
          <image style={icon} src={source} fit="contain" />
        ) : (
          <image style={icon} src={symbol("application-x-executable")} fit="contain" tint={palette.ink} />
        )}
      </view>
      {() => {
        const fraction = progress();
        return fraction !== undefined ? <Progress fraction={fraction} size={size} edge={slot.edge} /> : <Dots group={group} focused={focused} slot={slot} />;
      }}
      {() => count() > 0 && <Badge count={count()} />}
      {menu.view}
      <Previews group={group} slot={slot} state={previews} />
    </view>
  );
}

export function StartButton(props: { slot: Slot }) {
  const { button: size, buttonRadius } = props.slot.metrics;
  const sized = (style: Style): Style => ({ ...style, width: size, height: size, radius: buttonRadius });
  const open = () => {
    usePanelsOn(props.slot.output);
    toggleStart();
  };
  const keyed = focusable({ id: `${props.slot.output}:start`, output: props.slot.output, order: props.slot.order, activate: open });
  return (
    <view style={() => sized(startShown() && !startLeaving() ? startButtonOpen : keyed() ? startButtonFocused : startButton)} onClick={open} onDrag={pullPanel(props.slot, start, preparePull)}>
      <view class="size-5 group-active:squeeze">
        {MARK_PARTS.map((part) => (
          <image style={markParts[part]} src={() => markPart(part)} fit="contain" />
        ))}
      </view>
    </view>
  );
}

export function Apps(props: { slot: Slot }) {
  const { slot } = props;
  const listed = createMemo(() => {
    const settings = desktop()?.taskbar;
    const pinned = settings?.showPinned === false ? [] : (desktop()?.pinned ?? []);
    return groups(pinned, { output: settings?.windowsPerDisplay ? slot.output : null, currentWorkspace: !!settings?.windowsPerWorkspace });
  });
  const divided = createMemo(() => split(listed(), slot));
  const buttons = () => divided().shown.map((group, index) => ({ group, index }));
  return (
    <view style={{ direction: vertical(slot.edge) ? "column" : "row", align: "center", gap: slot.metrics.gap }}
      onLayout={(width, height) => slot.dock!.measure(vertical(slot.edge) ? height : width)}>
      <For each={buttons} by={item => JSON.stringify(item)}>
        {item => <AppButton {...item()} slot={slot} />}
      </For>
      {() => divided().hidden.length > 0 && <MoreApps slot={slot} items={divided().hidden} />}
    </view>
  );
}
