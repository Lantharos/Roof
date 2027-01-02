import { createMemo, For, symbol, tw } from "@lantharos/adler";
import { toplevels, workspaces, type Toplevel } from "@lantharos/adler/shell";

import { entered, enterWindow } from "../../windows/board.ts";

const button = tw("size-8 items-center justify-center rounded-full hover:bg-fill-12");
const selected = tw("size-8 items-center justify-center rounded-full bg-fill-18");

function applications() {
  const windows = toplevels()
    .filter(w => !w.minimized && w.workspace === workspaces().active)
    .sort((a, b) => a.id - b.id);
  return Array.from(Map.groupBy(windows, w => w.appId || w.identifier).values());
}

function cycle(windows: Toplevel[]) {
  const index = windows.findIndex(w => w.identifier === entered());
  enterWindow(windows.length === 1 && index === 0 ? "" : windows[(index + 1) % windows.length]!.identifier);
}

export function BoardDock() {
  const apps = createMemo(applications);
  return (
    <view class="h-9 gap-1 items-center">
      <For each={apps} by={group => group[0]!.identifier}>
        {group => {
          const first = () => group()[0]!;
          const active = () => group().some(w => w.identifier === entered());
          return (
            <view style={() => active() ? selected : button} onClick={() => cycle(group())}>
              {() =>
                first().icon || first().windowIcon ? (
                  <image class="size-6" src={() => first().icon || first().windowIcon!} fit="contain" />
                ) : (
                  <image class="size-6 tint-ink" src={symbol("application-x-executable")} fit="contain" />
                )
              }
            </view>
          );
        }}
      </For>
      <view style={button} onClick={() => enterWindow("")}>
        <image class="size-4 tint-ink" src={symbol("zoom-fit-best")} />
      </view>
    </view>
  );
}
