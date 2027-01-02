import { createSignal, onCleanup } from "@lantharos/adler";
import { app as lookup, controlToplevel, launch, post, toplevels, type Toplevel, type AppInfo } from "@lantharos/adler/shell";
import { t } from "../../../../../../app/i18n/index.ts";
import { grouped, type MenuEntry } from "../../../../../../app/menu/entries.ts";
import { desktop } from "../../feeds.ts";
import { MenuAnchor, type MenuAt } from "../../../../../../app/menu/anchor.tsx";
import { bare } from "../../taskbar/dock/groups.ts";
import { recentWindows } from "../../../../../../app/session/windows.ts";
import { allowed } from "../search/access.ts";
import { pinnedIds, type Cell } from "../apps.ts";
import { open } from "../launch.ts";
import { editName } from "../search/edit.ts";
import { recordLaunch } from "../search/history.ts";
import { closeStart, folder, highlighted } from "../state.ts";
import { dissolve, enter, launcher, move, unpin } from "./layout.ts";

const triggers = new Map<number, () => void>();
const [showing, setShowing] = createSignal<object | null>(null);
export const menuOpen = () => !!showing();
export const openMenu = () => triggers.get(Math.max(0, highlighted()))?.();

export function context(index: number, entries: () => MenuEntry[]) {
  const [anchor, set] = createSignal<MenuAt | null>(null);
  const close = () => { if (showing() === anchor()) setShowing(null); };
  function show(x: number, y: number) {
    const next = { x, y, entries };
    set(next);
    setShowing(next);
  }
  const trigger = () => show(34, 28);
  triggers.set(index, trigger);
  onCleanup(() => {
    if (triggers.get(index) === trigger) triggers.delete(index);
    close();
  });
  return { show, view: () => {
    const at = anchor();
    return at && showing() === at && <MenuAnchor at={at} close={close} />;
  } };
}

export function appEntries(app: AppInfo, inside = false, visible?: Toplevel[]): MenuEntry[] {
  const id = launcher(app.id);
  const windows = visible ?? toplevels().filter(window => bare(window.appId) === bare(id));
  const recent = recentWindows().find(window => windows.some(other => other.id === window.id));
  const present = () => {
    if (!recent) return open(app);
    closeStart();
    controlToplevel(recent.id, "activate");
  };
  const opening: MenuEntry[] = app.launchable ? [{ label: t("gust-open"), run: present }] : [];
  if (app.launchable && !app.actions.some(action => action.id === "new-window"))
    opening.push({ label: t("window-menu-new-window"), run: () => open(app) });
  for (const action of app.actions) opening.push({ label: action.name, run: () => {
    recordLaunch("command:" + id + ":" + action.id);
    closeStart();
    launch(app.id, [], action.id);
  } });
  const windowed: MenuEntry[] = windows.map(window => ({ label: window.title || app.name, run: () => {
    closeStart();
    controlToplevel(window.id, "activate");
  } }));
  if (windows.length === 1) {
    const window = windows[0]!;
    windowed.push({
      label: t(window.minimized ? "window-menu-restore" : "window-menu-minimize"),
      run: () => controlToplevel(window.id, window.minimized ? "activate" : "minimize"),
    }, {
      label: t(window.maximized ? "window-menu-unmaximize" : "window-menu-maximize"),
      run: () => controlToplevel(window.id, window.maximized ? "unmaximize" : "maximize"),
    });
  }
  const managing: MenuEntry[] = [];
  const prefs = desktop();
  if (app.launchable && prefs?.taskbar.showPinned) {
    const pinned = prefs.pinned.some(other => bare(other) === bare(id));
    managing.push({ label: t(pinned ? "window-menu-unpin" : "window-menu-pin"), run: () =>
      post("start", { favorites: pinned ? prefs.pinned.filter(other => bare(other) !== bare(id)) : [...prefs.pinned, id] }) });
  }
  if (!visible && !prefs?.startPalette) {
    const pinned = pinnedIds().has(bare(id));
    managing.push({ label: t(pinned ? "gust-unpin" : "gust-pin"), run: () => pinned ? unpin(id) : move(id, null) });
    if (inside) managing.push({ label: t("gust-move-out-of-folder"), run: () => move(id, null) });
  }
  const monitor = "com.lantharos.barometer";
  if (windows.length && app.launchable && bare(id) !== monitor && allowed(monitor) && lookup(monitor).launchable)
    managing.push({ label: t("window-menu-show-in-barometer"), run: () => {
      closeStart();
      launch(monitor, ["barometer:" + id]);
    } });
  const closing: MenuEntry[] = windows.length ? [{ label: t("window-menu-close", { count: windows.length }),
    run: () => windows.forEach(window => controlToplevel(window.id, "close")) }] : [];
  return grouped([opening, windowed, managing, closing]);
}

export function cellEntries(cell: Cell): MenuEntry[] {
  if (cell.kind === "app") return appEntries(cell.app, !!folder());
  return [
    { label: t("gust-folder-open"), run: () => enter(cell.id) },
    { label: t("gust-folder-rename"), run: () => { enter(cell.id); editName(cell.folder.name); } },
    { label: t("gust-folder-ungroup"), run: () => dissolve(cell.id) },
  ];
}
