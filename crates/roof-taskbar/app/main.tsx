import { render } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { desktop } from "./feeds.ts";

import { Dock } from "./dock.tsx";
import { End } from "./end.tsx";
import { Start } from "./start/start.tsx";
import { startShown } from "./start/state.ts";
import { bounceLaunches } from "./launches.ts";
import { bindShortcuts } from "./shortcuts.ts";
import { Titlebars } from "./titlebar/titlebar.tsx";

function Taskbar() {
  return (
    <view class="w-full h-full flex items-center pl-1 glass bg-glass">
      <view class="w-0 grow" />
      <Dock />
      <view class="w-0 grow h-full flex justify-end">
        <End />
      </view>
      {() => startShown() && <Start />}
      <Titlebars />
    </view>
  );
}

followScheme(desktop);
bindShortcuts();
bounceLaunches();
render(() => <Taskbar />);
