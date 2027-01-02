import { controlToplevel, toplevels, type Toplevel } from "@lantharos/adler/shell";

import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { rank, searchable, type Query, type Searchable } from "../ranking.ts";

const LIMIT = 5;
const BIAS = 0.1;

interface WindowEntry extends Searchable {
  window: Toplevel;
  title: string;
}

export class WindowResults {
  private entries = new Map<number, WindowEntry>();

  constructor(private readonly close: () => void) {}

  find(search: Query): Ranked[] {
    this.entries = new Map(
      toplevels().map((window) => {
        const { id, title, name } = window;
        const known = this.entries.get(id);
        if (known?.title === title) return [id, known] as const;
        return [id, searchable({ window, title }, `window:${id}`, title, name ? [name] : [])] as const;
      }),
    );
    return rank([...this.entries.values()], search, BIAS, () => 0)
      .slice(0, LIMIT)
      .map(({ entry, score }) => ({ item: this.item(entry.window), score }));
  }

  item(window: Toplevel): SearchItem {
    const source = window.icon || window.windowIcon;
    return {
      key: `window:${window.id}`,
      preview: { window: window.id },
      title: window.title || window.name,
      description: window.name,
      icon: source ? { src: source, symbolic: false } : symbolIcon("application-x-executable"),
      activate: () => {
        this.close();
        controlToplevel(window.id, "activate");
      },
    };
  }
}
