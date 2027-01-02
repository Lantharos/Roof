import { post, type AppInfo } from "@lantharos/adler/shell";
import { t } from "../../../../../../app/i18n/index.ts";
import { desktop, type StartLayout } from "../../feeds.ts";
import { editName } from "../search/edit.ts";
import { folder, setFolder, setHighlighted, setScrolled } from "../state.ts";

export const launcher = (id: string) => id.replace(/\.desktop$/, "") + ".desktop";

function edit() {
  const saved = desktop()?.start;
  const layout: StartLayout = saved ? JSON.parse(JSON.stringify(saved)) : { items: [], folders: {} };
  const { folders } = layout;
  function remove(id: string) {
    layout.items = layout.items.filter(item => item !== id);
    for (const group of Object.values(folders)) group.apps = group.apps.filter(item => item !== id);
  }
  function save() {
    for (const [id, group] of Object.entries(folders)) {
      if (group.apps.length) continue;
      delete folders[id];
      layout.items = layout.items.filter(item => item !== id);
      if (folder() === id) enter(null);
    }
    post("start", { layout });
  }
  return { layout, remove, save };
}

export function adopt(apps: AppInfo[]) {
  const prefs = desktop();
  if (!prefs || !apps.length) return;
  const ids = apps.map(app => launcher(app.id));
  const known = new Set(prefs.knownApps);
  if (ids.length === known.size && ids.every(id => known.has(id))) return;
  const { layout } = edit();
  const pinned = new Set([...layout.items, ...Object.values(layout.folders).flatMap(group => group.apps)]);
  const fresh = known.size && prefs.pinNew ? ids.filter(id => !known.has(id) && !pinned.has(id)) : [];
  layout.items.push(...fresh);
  post("start", { known: ids, layout: fresh.length ? layout : undefined });
}

export function enter(id: string | null) {
  editName(null);
  setFolder(id);
  setScrolled(0);
  setHighlighted(-1);
}

export function unpin(id: string) {
  const { remove, save } = edit();
  remove(id);
  save();
}

export function move(id: string, into: string | null, target?: string, after = false) {
  const { layout, remove, save } = edit();
  if (id === target || (into && (layout.folders[id] || !layout.folders[into]))) return;
  remove(id);
  const items = into ? layout.folders[into]!.apps : layout.items;
  const index = target ? items.indexOf(target) : -1;
  items.splice(index < 0 ? items.length : index + Number(after), 0, id);
  save();
}

export function combine(id: string, target: string) {
  const { layout, remove, save } = edit();
  if (id === target || layout.folders[id]) return;
  if (layout.folders[target]) return move(id, target);
  const index = layout.items.indexOf(target);
  if (index < 0) return;
  const key = "folder:" + Date.now().toString(36);
  layout.items[index] = key;
  remove(id);
  layout.folders[key] = { name: t("gust-folder-default-name"), apps: [target, id] };
  save();
}

export function rename(id: string, name: string) {
  const { layout, save } = edit();
  const group = layout.folders[id];
  if (!group || !name.trim() || group.name === name.trim()) return;
  group.name = name.trim();
  save();
}

export function dissolve(id: string) {
  const { layout, save } = edit();
  const group = layout.folders[id];
  if (!group) return;
  layout.items.splice(layout.items.indexOf(id), 1, ...group.apps);
  delete layout.folders[id];
  save();
}
