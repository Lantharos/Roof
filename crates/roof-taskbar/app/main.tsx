import { render } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { desktop } from "./feeds.ts";

import { Dock } from "./dock.tsx";
import { End } from "./end.tsx";

function Taskbar() {
  return (
    <view class="w-full h-full flex items-center pl-1 glass bg-glass">
      <view class="w-0 grow" />
      <Dock />
      <view class="w-0 grow h-full flex justify-end">
        <End />
      </view>
    </view>
  );
}

followScheme(desktop);
render(() => <Taskbar />);
