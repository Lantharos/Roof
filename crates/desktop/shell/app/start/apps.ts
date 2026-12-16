import { apps, createMemo, createSignal, type AppInfo } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { desktop, type Folder } from "../feeds.ts";
import { folder, query } from "./state.ts";

export type Cell = { kind: "app"; app: AppInfo } | { kind: "folder"; id: string; folder: Folder; apps: AppInfo[] };
export type Row = { kind: "group"; title: string } | { kind: "app"; app: AppInfo };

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

const enum Rank {
  Prefix,
  Name,
  Described,
  None,
}

function matchOf(entry: AppInfo, wanted: string): { rank: Rank; at: number } {
  const at = entry.name.toLocaleLowerCase().indexOf(wanted);
  if (at === 0) return { rank: Rank.Prefix, at };
  if (at > 0) return { rank: Rank.Name, at };
  const described = [entry.genericName ?? "", ...entry.keywords].some((word) => word.toLocaleLowerCase().includes(wanted));
  return { rank: described ? Rank.Described : Rank.None, at: 0 };
}

export const results = createMemo<Row[]>(() => {
  const wanted = query().trim().toLocaleLowerCase();
  if (!wanted) return [];
  const scored = installed()
    .map((entry) => ({ entry, ...matchOf(entry, wanted) }))
    .filter(({ rank }) => rank !== Rank.None)
    .sort((a, b) => a.rank - b.rank || a.at - b.at);
  if (!scored.length) return [];
  const [best, ...rest] = scored;
  return [
    { kind: "group", title: t("gust-search-best-match") },
    { kind: "app", app: best!.entry },
    ...(rest.length ? [{ kind: "group" as const, title: t("gust-search-group-apps") }, ...rest.map(({ entry }) => ({ kind: "app" as const, app: entry }))] : []),
  ];
});
