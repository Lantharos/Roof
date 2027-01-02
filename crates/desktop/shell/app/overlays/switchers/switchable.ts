import { workspaces, type Toplevel } from "@lantharos/adler/shell";

import { recentWindows } from "../../../../../../app/session/windows.ts";
import { desktop } from "./windows/feeds.ts";

export const onActiveWorkspace = (window: Toplevel) => window.workspace === null || window.workspace === workspaces().active;

export function switchableWindows(sameApp: boolean): Toplevel[] {
  const fromWorkspace = sameApp ? desktop()?.groupFromWorkspace : (desktop()?.windowsFromWorkspace ?? true);
  const recent = recentWindows().filter((window) => !fromWorkspace || onActiveWorkspace(window));
  if (!sameApp) return recent;
  const focusedApp = recentWindows().find((window) => window.activated)?.appId;
  return recent.filter((window) => window.appId === focusedApp);
}
