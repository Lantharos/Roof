import { launch, type AppInfo } from "@lantharos/adler/shell";

import { appKey, recordLaunch } from "../history.ts";
import { appIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { rank, searchable, type Query, type Searchable } from "../ranking.ts";


interface AppEntry extends Searchable {
  app: AppInfo;
}

export const searchTerms = (app: AppInfo) => (app.genericName ? [app.genericName, ...app.keywords] : app.keywords);

export function launchApp(app: AppInfo, close: () => void) {
  recordLaunch(appKey(app.id));
  launch(app.id);
  close();
}

export class AppResults {
  private entries: AppEntry[] = [];

  constructor(
    private readonly close: () => void,
  ) {}

  update(apps: AppInfo[]) {
    this.entries = apps.map((app) => searchable({ app }, appKey(app.id), app.name, searchTerms(app)));
  }

  find(search: Query, launches: (key: string) => number): Ranked[] {
    return rank(this.entries, search, 0, launches)
      .map(({ entry, score }) => ({ item: this.item(entry), score }));
  }

  private item({ app, key }: AppEntry): SearchItem {
    return {
      key,
      title: app.name,
      description: app.description,
      icon: appIcon(app),
      activate: () => launchApp(app, this.close),
      app,
    };
  }
}
