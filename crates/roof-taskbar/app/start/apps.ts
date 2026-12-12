import { apps, createMemo, createSignal, type AppInfo } from "@lantharos/adler";

import { desktop, type Folder } from "../feeds.ts";
import { folder, query } from "./state.ts";

export type Cell = { kind: "app"; app: AppInfo } | { kind: "folder"; id: string; folder: Folder; apps: AppInfo[] };
export type Row = { kind: "group"; title: string } | { kind: "app"; app: AppInfo };

const bare = (id: string) => id.replace(/\.desktop$/, "");
const launchable = () => apps().filter((entry) => entry.launchable);
const [installed, setInstalled] = createSignal(launchable());
const byId = createMemo(() => new Map(installed().map((entry) => [bare(entry.id), entry])));
const LETTER = /\p{L}/u;

const find = (id: string) => byId().get(bare(id));

export function refreshApps() {
  setInstalled(launchable());
}

export const cells = createMemo<Cell[]>(() => {
  const layout = desktop()?.start ?? { items: [], folders: {} };
  const opened = folder();
  const ids = opened ? layout.folders[opened]?.apps ?? [] : layout.items;
  return ids.flatMap((id): Cell[] => {
    const grouped = !opened ? layout.folders[id] : undefined;
    if (grouped) {
      const members = grouped.apps.flatMap((member) => find(member) ?? []);
      return members.length ? [{ kind: "folder", id, folder: grouped, apps: members }] : [];
    }
    const entry = find(id);
    return entry ? [{ kind: "app", app: entry }] : [];
  });
});

export const pinnedIds = createMemo(() => {
  const layout = desktop()?.start;
  if (!layout) return new Set<string>();
  return new Set([...layout.items, ...Object.values(layout.folders).flatMap((grouped) => grouped.apps)].map(bare));
});

function initial(entry: AppInfo): string {
  const letter = entry.name.normalize("NFD").charAt(0).toLocaleUpperCase();
  return LETTER.test(letter) ? letter : "#";
}

export const allRows = createMemo<Row[]>(() => {
  const rows: Row[] = [];
  let current = "";
  for (const entry of installed()) {
    const letter = initial(entry);
    if (letter !== current) rows.push({ kind: "group", title: (current = letter) });
    rows.push({ kind: "app", app: entry });
  }
  return rows;
});

export const results = createMemo<Row[]>(() => {
  const wanted = query().trim().toLocaleLowerCase();
  if (!wanted) return [];
  const scored = installed()
    .map((entry) => ({ entry, at: entry.name.toLocaleLowerCase().indexOf(wanted) }))
    .filter(({ at }) => at >= 0)
    .sort((a, b) => Number(a.at !== 0) - Number(b.at !== 0) || a.at - b.at);
  if (!scored.length) return [];
  const [best, ...rest] = scored;
  return [
    { kind: "group", title: "Best match" },
    { kind: "app", app: best!.entry },
    ...(rest.length ? [{ kind: "group" as const, title: "Apps" }, ...rest.map(({ entry }) => ({ kind: "app" as const, app: entry }))] : []),
  ];
});
