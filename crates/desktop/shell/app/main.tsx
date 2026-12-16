import { hideLayer, render } from "@lantharos/adler";

import { followScheme } from "../../../../app/scheme.ts";
import { Taskbars } from "./bar/surfaces/bars.tsx";
import { desktop } from "./feeds.ts";
import { navigateWithKeyboard } from "./bar/keyboard/keys.ts";
import { bounceLaunches } from "./launches.ts";
import { bindShortcuts } from "./shortcuts.ts";
import { Titlebars } from "./titlebar/titlebar.tsx";

followScheme(desktop);
bindShortcuts();
bounceLaunches();
navigateWithKeyboard();
hideLayer();
render(() => (
  <view>
    <Taskbars />
    <Titlebars />
  </view>
));
