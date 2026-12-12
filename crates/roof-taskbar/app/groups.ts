import { app, toplevels, type AppInfo, type Toplevel } from "@lantharos/adler";

export interface Group {
  key: string;
  app: AppInfo;
  windows: Toplevel[];
}

const bare = (id: string) => id.replace(/\.desktop$/, "").toLowerCase();

export function groups(pinned: string[]): Group[] {
  const listed = new Map<string, Group>();
  for (const id of pinned) listed.set(bare(id), { key: bare(id), app: app(id), windows: [] });
  for (const window of toplevels()) {
    const key = bare(window.appId) || `window-${window.id}`;
    let group = listed.get(key);
    if (!group) listed.set(key, (group = { key, app: app(window.appId), windows: [] }));
    group.windows.push(window);
  }
  return [...listed.values()].filter((group) => group.windows.length > 0 || group.app.launchable);
}
