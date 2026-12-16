import { hideLayer, render } from "@lantharos/adler";

import { followScheme } from "../../../../app/scheme.ts";
import { followRecent } from "../../../../app/windows.ts";
import { desktop } from "./feeds.ts";
import { Alerts } from "./overlays/alerts/alerts.tsx";
import { followOsd, OsdLayers } from "./overlays/osd/osd.tsx";
import { Dim, followDim } from "./overlays/session/dim.tsx";
import { SessionDialog } from "./overlays/session/session.tsx";
import { followLayoutSwitcher, LayoutSwitcher } from "./overlays/switchers/layouts/layouts.tsx";
import { followWindowSwitcher, WindowSwitcher } from "./overlays/switchers/windows/windows.tsx";
import { bindShortcuts } from "./shortcuts.ts";
import { navigateWithKeyboard } from "./taskbar/keyboard/keys.ts";
import { bounceLaunches } from "./taskbar/dock/launches.ts";
import { Taskbars } from "./taskbar/surfaces/bars.tsx";
import { Titlebars } from "./titlebars/titlebar.tsx";

followScheme(desktop);
followRecent();
bindShortcuts();
bounceLaunches();
navigateWithKeyboard();
followOsd();
followLayoutSwitcher();
followWindowSwitcher();
followDim();
hideLayer();
render(() => (
  <view>
    <Taskbars />
    <Titlebars />
    <Alerts />
    <OsdLayers />
    <LayoutSwitcher />
    <WindowSwitcher />
    <SessionDialog />
    <Dim />
  </view>
));
