import { controlToplevel, createSignal, launch, symbol, tw, type Files, type Style } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";
import { desktop } from "./feeds.ts";
import { groups, type Group } from "./groups.ts";
import { lifted } from "./launches.ts";
import { MARK_PARTS, markPart, type MarkPart } from "./mark.ts";
import { toggleStart } from "./start/start.tsx";
import { closeStart, startLeaving, startShown } from "./start/state.ts";

const BUTTON = 40;
const DOT = 4;
const DOT_GAP = 3;
const MOST_DOTS = 4;

const button = tw("group size-10 flex-col items-center pt-1.5 gap-0.5 rounded-xl hover:bg-hover active:bg-pressed");
const icon = tw("size-7 group-hover:-translate-y-1 group-active:squeeze");
const hop = { settle: "thrown" as const };
const lift = { ...hop, y: -6 };
const plate = { ...tw("absolute inset-0 rounded-xl bg-plate"), layoutId: "plate" };
const dropping = tw("absolute inset-0 rounded-xl bg-hover");
const attention = tw("absolute inset-0 rounded-xl bg-attention starting:opacity-0");
const startButton = tw("group size-10 items-center justify-center rounded-xl hover:bg-hover active:bg-pressed");
const startButtonOpen = tw("group size-10 items-center justify-center rounded-xl bg-pressed hover:bg-pressed active:bg-pressed");
const markParts: Record<MarkPart, Style> = {
  topLeft: tw("absolute inset-0 ease-release group-hover:-translate-x-[1.2px] group-hover:-translate-y-[1.2px] group-active:translate-x-[1.4px] group-active:translate-y-[1.4px]"),
  swoosh: tw("absolute inset-0 ease-release delay-[30ms] origin-[77.88%_22.12%] group-hover:translate-x-[1.2px] group-hover:-translate-y-[1.2px] group-hover:-rotate-[14deg] group-active:-translate-x-[1.4px] group-active:translate-y-[1.4px]"),
  bottomRight: tw("absolute inset-0 ease-release delay-[60ms] group-hover:translate-x-[1.2px] group-hover:translate-y-[1.2px] group-active:-translate-x-[1.4px] group-active:-translate-y-[1.4px]"),
  bottomLeft: tw("absolute inset-0 ease-release delay-[90ms] group-hover:-translate-x-[1.2px] group-hover:translate-y-[1.2px] group-active:translate-x-[1.4px] group-active:-translate-y-[1.4px]"),
};

function activate(group: Group) {
  closeStart();
  const { windows } = group;
  if (windows.length === 0) return launch(group.app.id);
  const current = windows.findIndex((window) => window.activated);
  if (current === -1) return controlToplevel(windows[0]!.id, "activate");
  if (windows.length === 1) return controlToplevel(windows[0]!.id, "minimize");
  controlToplevel(windows[(current + 1) % windows.length]!.id, "activate");
}

function openFiles(group: Group, hover: (over: boolean) => void): Files | undefined {
  if (!group.app.opensFiles) return undefined;
  return {
    hover,
    drop: (uris) => {
      closeStart();
      launch(group.app.id, uris);
    },
  };
}

function Dots(props: { group: Group; focused: boolean }) {
  const count = Math.min(MOST_DOTS, props.group.windows.length);
  const width = props.focused ? Math.min(DOT * 3, Math.floor((BUTTON - 8 - (count - 1) * DOT_GAP) / Math.max(1, count))) : DOT;
  const dot = { width, height: DOT, radius: 2, background: props.focused ? palette.ink : palette.dot };
  return (
    <view class="h-1 flex gap-[3px]">
      {Array.from({ length: count }, () => (
        <view style={dot} />
      ))}
    </view>
  );
}

function AppButton(props: { group: Group }) {
  const { group } = props;
  const focused = group.windows.some((window) => window.activated);
  const urgent = group.windows.some((window) => window.urgent);
  const source = group.app.icon || group.windows.find((window) => window.windowIcon)?.windowIcon;
  const [over, setOver] = createSignal(false);
  return (
    <view style={button} represents={group.windows.map((window) => window.id)} onClick={() => activate(group)} onFiles={openFiles(group, setOver)}>
      {() => over() && <view style={dropping} />}
      {urgent && <view style={attention} />}
      {focused && <view style={plate} />}
      <view style={() => (lifted().includes(group.key) ? lift : hop)}>
        {source ? (
          <image style={icon} src={source} fit="contain" />
        ) : (
          <image style={icon} src={symbol("application-x-executable")} fit="contain" tint={palette.ink} />
        )}
      </view>
      <Dots group={group} focused={focused} />
    </view>
  );
}

export function Dock() {
  return (
    <view class="flex items-center gap-0.5">
      <view style={() => (startShown() && !startLeaving() ? startButtonOpen : startButton)} onClick={toggleStart}>
        <view class="size-5 group-active:squeeze">
          {MARK_PARTS.map((part) => (
            <image style={markParts[part]} src={() => markPart(part)} fit="contain" />
          ))}
        </view>
      </view>
      {() => groups(desktop()?.pinned ?? []).map((group) => <AppButton group={group} />)}
    </view>
  );
}
