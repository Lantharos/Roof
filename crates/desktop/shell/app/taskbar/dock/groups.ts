import { app, launching, toplevels, workspaces, type AppInfo, type Toplevel } from "@lantharos/adler/shell";

import { allowed } from "../../start/search/access.ts";
import { alertingApps } from "../../overlays/alerts/alerting.ts";

export interface Group {
  key: string;
  app: AppInfo;
  windows: Toplevel[];
}

export const bare = (id: string) => id.replace(/\.desktop$/, "").toLowerCase();

export interface Shown {
  output: number | null;
  currentWorkspace: boolean;
}

const onCurrentWorkspace = (window: Toplevel) => window.workspace === null || window.workspace === workspaces().active;

export function groups(pinned: string[], shown: Shown): Group[] {
  const listed = new Map<string, Group>();
  for (const id of pinned.filter(allowed)) listed.set(bare(id), { key: bare(id), app: app(id), windows: [] });
  for (const window of toplevels()) {
    if (shown.output !== null && window.output !== shown.output) continue;
    if (shown.currentWorkspace && !onCurrentWorkspace(window)) continue;
    const key = bare(window.appId) || `window-${window.id}`;
    let group = listed.get(key);
    if (!group) listed.set(key, (group = { key, app: app(window.appId), windows: [] }));
    group.windows.push(window);
  }
  for (const id of [...launching(), ...alertingApps()]) {
    if (allowed(id) && !listed.has(bare(id))) listed.set(bare(id), { key: bare(id), app: app(id), windows: [] });
  }
  return [...listed.values()].filter((group) => group.windows.length > 0 || group.app.launchable);
}
