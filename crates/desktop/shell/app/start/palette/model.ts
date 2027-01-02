import { createMemo } from "@lantharos/adler";
import { outputs, toplevels } from "@lantharos/adler/shell";
import { t } from "../../../../../../app/i18n/index.ts";
import { desktop } from "../../feeds.ts";
import { panelOutput } from "../../taskbar/frame/anchors.ts";
import { allRows, results, type Row } from "../apps.ts";
import { installed } from "../installed.ts";
import { launchWeigher } from "../search/history.ts";
import { AppResults } from "../search/providers/apps.ts";
import { WindowResults } from "../search/providers/windows.ts";
import { query as terms, startsName } from "../search/ranking.ts";
import { category, closeStart, query, setCategory, setHighlighted, setQuery, setScrolled } from "../state.ts";

const aliases = {
  office: ["office", "productivity"], graphics: ["graphics", "photography"],
  audiovideo: ["audiovideo", "audio", "video", "music"], game: ["game", "games"],
  development: ["development"], education: ["education"], science: ["science"],
  network: ["network", "internet"], utility: ["utility", "utilities"], system: ["system"],
};
const categories = new Map(Object.entries(aliases).flatMap(([group, names]) => names.map(name => [name, group] as const)));
const classified = createMemo(() => installed().map(app => ({
  app, groups: app.categories.map(name => categories.get(name.toLowerCase())),
})));
export const choices = createMemo(() => {
  const present = new Set(classified().flatMap(item => item.groups));
  return ["all", ...(toplevels().length ? ["open"] : []), ...Object.keys(aliases).filter(name => present.has(name))];
});
export const paletteMode = createMemo(() => !!desktop()?.startPalette);
export const paletteGrid = createMemo(() => {
  if (!paletteMode()) return false;
  if (!query().trim()) return category() !== "open";
  const best = results()[1];
  return best?.kind === "app" && startsName(best.app.name, terms(query()));
});
const windowResults = new WindowResults(closeStart);
export const listing = createMemo<Row[]>(() => {
  if (query()) return results();
  if (!paletteMode()) return allRows();
  if (category() !== "open") return [];
  return [{ kind: "group", title: t("gust-search-group-windows") },
    ...toplevels().map(window => ({ kind: "result" as const, item: windowResults.item(window) }))];
});
const matches = createMemo(() => {
  const index = new AppResults(closeStart);
  index.update(installed());
  return index;
});
export const sheet = createMemo(() => {
  if (!paletteGrid()) return [];
  if (query()) return matches().find(terms(query()), launchWeigher()).map(({ item }) => item.app!);
  return classified().filter(item => category() === "all" || item.groups.includes(category())).map(item => item.app);
});

const screen = () => outputs().find(display => display.id === panelOutput());
export const width = () => Math.min(820, (screen()?.width ?? 844) - 24);
export const columns = () => Math.max(1, Math.floor((width() - 40) / 96));
export const pageRows = () => Math.max(1, Math.min(4, Math.floor(((screen()?.height ?? 720) - 172) / 116)));
export const room = () => pageRows() * 116;

export function choose(name: string) {
  setCategory(name);
  setQuery("");
  setHighlighted(-1);
  setScrolled(0);
}
