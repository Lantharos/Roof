import { controlToplevel, launch, spawn, tw } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";
import { desktop } from "./feeds.ts";
import { groups, type Group } from "./groups.ts";
import { startMark } from "./mark.ts";

const BUTTON = 40;
const DOT = 4;
const DOT_GAP = 3;
const MOST_DOTS = 4;

const button = tw("size-10 flex-col items-center pt-1.5 gap-0.5 rounded-xl hover:bg-hover active:bg-pressed");
const plated = tw("size-10 flex-col items-center pt-1.5 gap-0.5 rounded-xl bg-plate hover:bg-plate active:bg-pressed");
const startButton = tw("size-10 items-center justify-center rounded-xl hover:bg-hover active:bg-pressed");

function activate(group: Group) {
  const { windows } = group;
  if (windows.length === 0) return launch(group.app.id);
  const current = windows.findIndex((window) => window.activated);
  if (current === -1) return controlToplevel(windows[0]!.id, "activate");
  if (windows.length === 1) return controlToplevel(windows[0]!.id, "minimize");
  controlToplevel(windows[(current + 1) % windows.length]!.id, "activate");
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
  return (
    <view style={focused ? plated : button} represents={group.windows.map((window) => window.id)} onClick={() => activate(group)}>
      {group.app.icon ? (
        <image class="size-7" src={group.app.icon} fit="contain" />
      ) : (
        <view class="size-7 items-center justify-center text-sm font-semibold text-ink">{group.app.name.slice(0, 1).toUpperCase()}</view>
      )}
      <Dots group={group} focused={focused} />
    </view>
  );
}

export function Dock() {
  return (
    <view class="flex items-center gap-0.5">
      <view style={startButton} onClick={() => spawn("roof-start")}>
        <image class="size-5" src={() => startMark()} fit="contain" />
      </view>
      {() => groups(desktop()?.pinned ?? []).map((group) => <AppButton group={group} />)}
    </view>
  );
}
