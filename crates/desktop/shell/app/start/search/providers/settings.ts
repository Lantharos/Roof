import { shownPage } from "../access.ts";
import { createEffect, createMemo } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";
import { language, t } from "../../../../../../../app/i18n/index.ts";
import { openSettings } from "../../../panels/quick/state.ts";
import { recordLaunch } from "../history.ts";
import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { rank, searchable, type Query } from "../ranking.ts";
import { startShown } from "../../state.ts";

const LIMIT = 4;
const BIAS = 0.4;

interface SettingsPage {
  id: string;
  title: string;
  symbol: string;
  keywords: string[];
}

const listed = feed<SettingsPage[]>("settings-pages");
const pages = createMemo(() => (listed() ?? []).map((page) => searchable({ page }, `setting:${page.id}`, page.title, page.keywords)));

export class SettingsResults {
  constructor(private readonly close: () => void) {
    createEffect(() => {
      if (startShown()) post("start", { language: language() });
    });
  }

  find(search: Query, launches: (key: string) => number): Ranked[] {
    return rank(pages().filter(({ page }) => shownPage(page.id)), search, BIAS, launches)
      .slice(0, LIMIT)
      .map(({ entry, score }) => ({ item: this.item(entry.page, entry.key), score }));
  }

  private item(page: SettingsPage, key: string): SearchItem {
    return {
      key,
      title: page.title,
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
