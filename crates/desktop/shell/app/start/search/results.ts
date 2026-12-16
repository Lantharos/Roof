import { createMemo, type AppInfo } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import type { Row } from "../apps.ts";
import { closeStart, query } from "../state.ts";
import { calculate } from "./calculate.ts";
import { launchWeigher } from "./history.ts";
import { ActionResults } from "./providers/actions.ts";
import { AppResults } from "./providers/apps.ts";
import { CommandResults } from "./providers/commands.ts";
import { SettingsResults } from "./providers/settings.ts";
import { webItem } from "./providers/web.ts";
import { WindowResults } from "./providers/windows.ts";
import { query as terms } from "./ranking.ts";

export function searchResults(installed: () => AppInfo[]) {
  const apps = new AppResults(closeStart);
  const commands = new CommandResults(closeStart);
  const actions = new ActionResults(closeStart);
  const settings = new SettingsResults(closeStart);
  const windows = new WindowResults(closeStart);
  let indexed: AppInfo[] = [];
  const calculation = createMemo(() => calculate(query().trim()));
  return createMemo<Row[]>(() => {
    const text = query().trim();
    if (!text) return [];
    if (indexed !== installed()) {
      indexed = installed();
      apps.update(indexed);
      commands.update(indexed);
    }
    const search = terms(text);
    const launches = launchWeigher();
    const found = [
      ...apps.find(search, launches),
      ...commands.find(search, launches),
      ...actions.find(search, launches),
      ...settings.find(search, launches),
      ...windows.find(search),
    ].sort((a, b) => a.score - b.score);
    const items = found.map(({ item }) => item);
    const answer = calculation();
    if (answer) items.unshift(answer);
    items.push(webItem(text, closeStart));
    const rows: Row[] = [{ kind: "group", title: t("gust-search-best-match") }];
    for (const [index, item] of items.entries()) {
      if (index > 0 && (index === 1 || !!item.app !== !!items[index - 1]!.app)) rows.push({ kind: "group", title: item.app ? t("gust-search-group-apps") : t("start-results") });
      rows.push(item.app ? { kind: "app", app: item.app } : { kind: "result", item });
    }
    return rows;
  });
}
