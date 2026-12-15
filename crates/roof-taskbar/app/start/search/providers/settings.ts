import { openSettings } from "../../../quick/state.ts";
import { recordLaunch } from "../history.ts";
import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { SETTINGS_PAGES, type SettingsPage } from "../pages.ts";
import { rank, searchable, type Query, type Searchable } from "../ranking.ts";

const LIMIT = 4;
const BIAS = 0.4;

function description(page: SettingsPage): string {
  const [panel, section] = page.id.split("/");
  if (!section) return "Settings";
  return `${SETTINGS_PAGES.find((candidate) => candidate.id === panel)!.title} settings`;
}

const keywords = (page: SettingsPage) =>
  page.keywords
    .split(",")
    .map((word) => word.trim())
    .filter(Boolean);

const PAGES = SETTINGS_PAGES.map((page) => searchable({ page }, `setting:${page.id}`, page.title, keywords(page)));

export class SettingsResults {
  constructor(private readonly close: () => void) {}

  find(search: Query, launches: (key: string) => number): Ranked[] {
    return rank(PAGES, search, BIAS, launches)
      .slice(0, LIMIT)
      .map(({ entry, score }) => ({ item: this.item(entry.page, entry.key), score }));
  }

  private item(page: SettingsPage, key: string): SearchItem {
    return {
      key,
      title: page.title,
      description: description(page),
      icon: symbolIcon(page.symbol),
      activate: () => {
        recordLaunch(key);
        this.close();
        openSettings(page.id);
      },
    };
  }
}
