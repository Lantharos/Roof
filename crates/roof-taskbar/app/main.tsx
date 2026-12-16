import { hideLayer, render } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { Taskbars } from "./bar/bars.tsx";
import { desktop } from "./feeds.ts";
import { bounceLaunches } from "./launches.ts";
import { bindShortcuts } from "./shortcuts.ts";
import { Titlebars } from "./titlebar/titlebar.tsx";

followScheme(desktop);
bindShortcuts();
bounceLaunches();
hideLayer();
render(() => (
  <view>
    <Taskbars />
    <Titlebars />
  </view>
));
