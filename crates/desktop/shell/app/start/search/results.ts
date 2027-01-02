import { after, createMemo, createEffect, onCleanup, symbol } from "@lantharos/adler";
import { feed, post, type AppInfo } from "@lantharos/adler/shell";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import { act, controls } from "../../extensions/state.ts";
import { desktop } from "../../feeds.ts";
import type { Row } from "../apps.ts";
import { closeStart, query, startShown } from "../state.ts";
import { unrestricted } from "./access.ts";
import { warmStep } from "./answers/answers.ts";
import { calculate } from "./calculate.ts";
import { mentionsCurrency, parseRates, useRates } from "./calculator/currencies.ts";
import { launchWeigher } from "./history.ts";
import type { Ranked, SearchItem } from "./item.ts";
import { plannedItem } from "./planned.ts";
import { ActionResults } from "./providers/actions.ts";
import { AppResults } from "./providers/apps.ts";
import { CommandResults } from "./providers/commands.ts";
import { files } from "./providers/files.ts";
import { clipboard, emoji } from "./providers/pickers.ts";
import { SettingsResults } from "./providers/settings.ts";
import { webItem } from "./providers/web.ts";
import { WindowResults } from "./providers/windows.ts";
import { query as terms } from "./ranking.ts";

const WARM_UP_DELAY = 3000;
const WARM_UP_PAUSE = 20;

function warmAnswers() {
  createEffect(() => {
    const locale = formats();
    let cancel = after(WARM_UP_DELAY, function next() {
      if (warmStep(locale)) cancel = after(WARM_UP_PAUSE, next);
    });
    onCleanup(() => cancel());
  });
}

function group(rows: Row[], title: string, items: SearchItem[]) {
  if (!items.length) return;
  rows.push({ kind: "group", title });
  for (const item of items) rows.push(item.app ? { kind: "app", app: item.app } : { kind: "result", item });
}

export function searchResults(installed: () => AppInfo[]) {
  warmAnswers();
  const apps = new AppResults(closeStart);
  const commands = new CommandResults(closeStart);
  const actions = new ActionResults(closeStart);
  const settings = new SettingsResults(closeStart);
  const windows = new WindowResults(closeStart);
  const active = createMemo(() => startShown() ? query().trim() : "");
  const online = createMemo(() => desktop()?.onlineLookups);
  const providers = createMemo(() => JSON.stringify(controls()?.filter(item => item.kind === "search").map(item => item.control) ?? []));
  const rates = feed<{ eur: Record<string, number> }>("currency-rates");
  createEffect(() => {
    const text = active();
    for (const control of JSON.parse(providers()) as number[]) act(control, "search", text.length >= 2 ? text : "");
  });
  createEffect(() => {
    if (startShown() && unrestricted()) post("start", { prepare: true });
  });
  createEffect(() => {
    const text = active();
    post("start", { query: unrestricted() ? text : "", rates: !!online() && mentionsCurrency(text) });
  });
  const currencies = createMemo(() => {
    const value = rates();
    if (value) useRates(parseRates(JSON.stringify(value)), formats());
    return value;
  });
  const calculation = createMemo(() => { currencies(); return calculate(active()); });
  const planned = createMemo(() => { const text = active(); return text.length >= 2 ? plannedItem(text) : undefined; });
  let indexed: AppInfo[] = [];
  const instant = createMemo(() => {
    const text = active();
    if (!text) return [];
    const search = terms(text);
    const launches = launchWeigher();
    const extra = text.length >= 2;
    if (indexed !== installed()) {
      indexed = installed();
      apps.update(indexed);
      commands.update(indexed);
    }
    const groups: [string, Ranked[]][] = [
      ["gust-search-group-apps", apps.find(search, launches).slice(0, 8)],
      ["gust-search-group-commands", extra ? commands.find(search, launches) : []],
      ["gust-search-group-windows", extra ? windows.find(search) : []],
      ["gust-search-group-actions", actions.find(search, launches)],
      ["gust-search-group-settings", settings.find(search, launches)],
      ["gust-search-group-clipboard", extra ? clipboard(search) : []],
      ["gust-search-group-emoji", emoji(search)],
    ];
    return groups;
  });
  return createMemo<Row[]>(() => {
    const text = active();
    if (!text) return [];
    const { ranked, snippets } = unrestricted() ? files(text, terms(text)) : { ranked: [], snippets: [] };
    const groups = instant();
    const hits = [...groups.flatMap(([, hits]) => hits), ...ranked];
    const match = hits.reduce<Ranked | undefined>((best, hit) => !best || hit.score < best.score ? hit : best, undefined);
    const web = unrestricted() ? webItem(text, closeStart) : undefined;
    const event = planned();
    const best = calculation() ?? (event?.asked ? event.item : undefined) ?? match?.item ?? event?.item ?? web;
    const rows: Row[] = [];
    if (best) group(rows, t("gust-search-best-match"), [best]);
    const without = (hits: Ranked[]) => hits.filter(hit => hit.item !== best);
    const ordered = groups.map(([name, hits]) => [name, without(hits)] as const)
      .filter(([, hits]) => hits.length).sort(([, a], [, b]) => a[0]!.score - b[0]!.score);
    for (const [name, hits] of ordered) group(rows, t(name), hits.map(hit => hit.item));
    if (event && event.item !== best && !calculation()) group(rows, t("calendar-source"), [event.item]);
    group(rows, t("gust-search-group-files"), without(ranked).map(hit => hit.item));
    group(rows, t("gust-search-group-contents"), snippets);
    for (const provider of controls() ?? []) {
      if (provider.kind !== "search" || provider.query !== text || !provider.results.length) continue;
      group(rows, provider.title, provider.results.map((result, index) => ({
        key: provider.control + "/" + index, title: result.title, description: result.description ?? "",
        icon: { src: result.icon?.startsWith("/") ? result.icon : symbol(result.icon || "system-search"), symbolic: true },
        activate() { act(provider.control, "activate", index); closeStart(); },
      })));
    }
    if (web && web !== best) group(rows, t("gust-search-group-web"), [web]);
    return rows;
  });
}
