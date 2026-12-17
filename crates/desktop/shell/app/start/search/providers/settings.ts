import { shownPage } from "../access.ts";
import { createMemo } from "@lantharos/adler";
import { t } from "../../../../../../../app/i18n/index.ts";
import { openSettings } from "../../../panels/quick/state.ts";
import { recordLaunch } from "../history.ts";
import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { SETTINGS_PAGES, type SettingsPage } from "../pages.ts";
import { rank, searchable, type Query, type Searchable } from "../ranking.ts";

const LIMIT = 4;
const BIAS = 0.4;

const keywords = (page: SettingsPage) =>
  page.keywords
    .split(",")
    .map((word) => word.trim())
    .filter(Boolean);

const pages = createMemo(() => SETTINGS_PAGES.map((page) => searchable({ page }, `setting:${page.id}`, t(page.title), keywords(page))));

export class SettingsResults {
  constructor(private readonly close: () => void) {}

  find(search: Query, launches: (key: string) => number): Ranked[] {
    return rank(pages().filter(({ page }) => shownPage(page.id)), search, BIAS, launches)
      .slice(0, LIMIT)
      .map(({ entry, score }) => ({ item: this.item(entry.page, entry.key), score }));
  }

  private item(page: SettingsPage, key: string): SearchItem {
    return {
      key,
      title: t(page.title),
      description: t("start-settings"),
      icon: symbolIcon(page.symbol),
      activate: () => {
        recordLaunch(key);
        this.close();
        openSettings(page.id);
      },
    };
  }
}
