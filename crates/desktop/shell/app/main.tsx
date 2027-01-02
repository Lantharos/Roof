import { BoardNotes } from "./windows/notes.tsx";
import { boardShown } from "./windows/board.ts";
import { followBatteries } from "./panels/notifications/battery.ts";
import { followAlerts } from "./panels/calendar/alerts.ts";
import { SendSheet } from "./share/sheet.tsx";
import { Pickers } from "./pickers/pickers.tsx";
import { WindowTools } from "./windows/picker.tsx";
import { followWindows } from "./windows/tiling.ts";
import { Home } from "./home/home.tsx";
import { DesktopWidgets } from "./extensions/widgets/desktop.tsx";
import { FloatingPopups } from "./extensions/popups/panel.tsx";
import { followExtensions } from "./extensions/state.ts";
import { For, render } from "@lantharos/adler";
import { hideLayer, outputs } from "@lantharos/adler/shell";

import { followScheme } from "../../../../app/look/scheme.ts";
import { confirmStartup } from "../../../../app/session/startup.ts";
import { followRecent } from "../../../../app/session/windows.ts";
import { desktop } from "./feeds.ts";
import { Alerts } from "./overlays/alerts/alerts.tsx";
import { DisplayChange } from "./overlays/displays/change.tsx";
import { followOsd, OsdLayers } from "./overlays/osd/osd.tsx";
import { ScreenshotUi } from "./overlays/screenshot/screenshot.tsx";
import { followCapture } from "./overlays/screenshot/state.ts";
import { Arrival } from "./overlays/session/arrival.tsx";
import { Dim, followDim } from "./overlays/session/dim.tsx";
import { SessionDialog } from "./overlays/session/session.tsx";
import { Cycler, followCycler } from "./overlays/switchers/cycler/cycler.tsx";
import { followLayoutSwitcher, LayoutSwitcher } from "./overlays/switchers/layouts/layouts.tsx";
import { followPanelSwitcher, PanelSwitcher } from "./overlays/switchers/panels/panels.tsx";
import { followWindowSwitcher, WindowSwitcher } from "./overlays/switchers/windows/windows.tsx";
import { followTaskView, TaskView } from "./overlays/taskview/taskview.tsx";
import { followWorkspaceSwitcher, WorkspaceSwitcher } from "./overlays/workspaces/switcher.tsx";
import { bindShortcuts } from "./shortcuts.ts";
import { followSounds } from "./sounds.ts";
import { navigateWithKeyboard } from "./taskbar/keyboard/keys.ts";
import { Taskbars } from "./taskbar/surfaces/bars.tsx";
import { Titlebars } from "./titlebars/titlebar.tsx";

followScheme(desktop);
confirmStartup(() => !!desktop());
followExtensions();
followRecent();
followWindows();
followAlerts();
followBatteries();
followSounds();
bindShortcuts();
navigateWithKeyboard();
followOsd();
followLayoutSwitcher();
followWindowSwitcher();
followWorkspaceSwitcher();
followCycler();
followPanelSwitcher();
followTaskView();
followDim();
followCapture();
hideLayer();
render(() => (
  <view>
    <For each={() => boardShown() ? outputs() : []} by={screen => screen.id}>
      {screen => <layer class="w-full h-full glass bg-glass" place={() => ({ output: screen().id, level: "bottom", anchor: ["top", "left", "bottom", "right"], width: 0, height: 0, exclusiveZone: -1 })} />}
    </For>
    <BoardNotes />
    <Home />
    <DesktopWidgets />
    <FloatingPopups />
    <Taskbars />
    <Titlebars />
    <WindowTools />
    <Pickers />
    <SendSheet />
    <Alerts />
    <OsdLayers />
    <LayoutSwitcher />
    <WindowSwitcher />
    <WorkspaceSwitcher />
    <Cycler />
    <PanelSwitcher />
    <TaskView />
    <DisplayChange />
    <SessionDialog />
    <ScreenshotUi />
    <Arrival />
    <Dim />
  </view>
));
