import { launch, type AppInfo } from "@lantharos/adler/shell";

import { recordLaunch } from "../history.ts";
import { appIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { rank, searchable, type Query, type Searchable } from "../ranking.ts";

const LIMIT = 3;
const BIAS = 0.3;

interface CommandEntry extends Searchable {
  app: AppInfo;
  action: string;
  title: string;
}

export class CommandResults {
  private entries: CommandEntry[] = [];

  constructor(private readonly close: () => void) {}

  update(apps: AppInfo[]) {
    this.entries = apps.flatMap((app) =>
      app.actions.map(({ id, name }) => searchable({ app, action: id, title: name }, `command:${app.id}.desktop:${id}`, name, [app.name])),
    );
  }

  find(search: Query, launches: (key: string) => number): Ranked[] {
    return rank(this.entries, search, BIAS, launches)
      .slice(0, LIMIT)
      .map(({ entry, score }) => ({ item: this.item(entry), score }));
  }

  private item({ app, action, title, key }: CommandEntry): SearchItem {
    return {
      key,
      title,
      description: app.name,
      icon: appIcon(app),
      activate: () => {
        recordLaunch(key);
        this.close();
        launch(app.id, [], action);
      },
    };
  }
}
