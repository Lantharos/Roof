import { apps, createMemo, createSignal, type AppInfo } from "@lantharos/adler";

import type { SearchItem } from "./search/item.ts";
import { searchResults } from "./search/results.ts";
import { desktop, type Folder } from "../feeds.ts";
import { folder } from "./state.ts";

export type Cell = { kind: "app"; app: AppInfo } | { kind: "folder"; id: string; folder: Folder; apps: AppInfo[] };
export type Row = { kind: "result"; item: SearchItem } | { kind: "group"; title: string } | { kind: "app"; app: AppInfo };

const bare = (id: string) => id.replace(/\.desktop$/, "");
const [listed, setListed] = createSignal(0);
const installed = createMemo(() => (listed(), apps().filter((entry) => entry.launchable)));
const byId = createMemo(() => new Map(installed().map((entry) => [bare(entry.id), entry])));
const LETTER = /\p{L}/u;

const find = (id: string) => byId().get(bare(id));

export function refreshApps() {
  setListed(listed() + 1);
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

export const results = searchResults(installed);
