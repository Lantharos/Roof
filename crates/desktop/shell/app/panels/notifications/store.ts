import { createMemo } from "@lantharos/adler";
import { app, feed, launch, post } from "@lantharos/adler/shell";

export interface Action {
  key: string;
  label: string;
}

export interface Notice {
  id: number;
  app: string;
  name: string;
  icon: string | null;
  title: string;
  body: string;
  image: string | null;
  urgency: number;
  sound: string | null;
  soundSender: { pid: number | null; names: string[] } | null;
  enabled: boolean;
  banners: boolean;
  expanded: boolean;
  duringQuiet: "always" | "urgent" | "never";
  keep: boolean;
  resident: boolean;
  transient: boolean;
  actions: Action[];
  activatable: boolean;
  reply: { label: string; placeholder: string } | null;
  time: number;
  revision: number;
  restored: boolean;
}

export interface Group {
  key: string;
  title: string;
  icon: string | null;
  notices: Notice[];
}

export const CRITICAL = 2;
export const LOW = 0;

export const notices = feed<Notice[]>("notifications");
export const sharing = feed<boolean>("sharing");

export const shownNotices = createMemo(() => (notices() ?? []).filter((notice) => notice.enabled && notice.keep && !notice.transient));

function source(notice: Notice): { title: string; icon: string | null } {
  const known = notice.app ? app(notice.app) : null;
  if (known?.launchable) return { title: known.name, icon: known.icon || notice.icon };
  return { title: notice.name, icon: notice.icon };
}

export const groups = createMemo<Group[]>(() => {
  const byApp = new Map<string, Group>();
  for (const notice of [...shownNotices()].sort((a, b) => b.time - a.time)) {
    const key = notice.app || notice.name;
    let group = byApp.get(key);
    if (!group) byApp.set(key, (group = { key, ...source(notice), notices: [] }));
    group.notices.push(notice);
  }
  return [...byApp.values()];
});

export const sourceOf = source;

export function dismiss(ids: number[]) {
  if (ids.length === 0) return;
  post("notifications", { action: "dismiss", ids });
}

export function see(ids: number[]) {
  if (ids.length) post("notifications", { action: "seen", ids });
}

export function expire(id: number) {
  post("notifications", { action: "expire", id });
}

export function activate(notice: Notice) {
  if (notice.activatable) return invoke(notice, "default");
  if (notice.app && app(notice.app).launchable) launch(notice.app);
  if (!notice.resident) dismiss([notice.id]);
}

export function invoke(notice: Notice, key: string) {
  post("notifications", { action: "invoke", id: notice.id, key });
}

export function reply(notice: Notice, text: string) {
  post("notifications", { action: "reply", id: notice.id, text });
}
