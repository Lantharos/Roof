import { controlToplevel, toplevels, type Toplevel } from "@lantharos/adler";

import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { rank, searchable, type Query, type Searchable } from "../ranking.ts";

const LIMIT = 5;
const BIAS = 0.1;

interface WindowEntry extends Searchable {
  window: Toplevel;
}

export class WindowResults {
  private entries = new Map<number, WindowEntry>();

  constructor(private readonly close: () => void) {}

  find(search: Query): Ranked[] {
    this.entries = new Map(
      toplevels().map((window) => {
        const known = this.entries.get(window.id);
        if (known?.window.title === window.title) return [window.id, known] as const;
        return [window.id, searchable({ window }, `window:${window.id}`, window.title, window.name ? [window.name] : [])] as const;
      }),
    );
    return rank([...this.entries.values()], search, BIAS, () => 0)
      .slice(0, LIMIT)
      .map(({ entry, score }) => ({ item: this.item(entry.window), score }));
  }

  open(): SearchItem[] {
    return toplevels().map((window) => this.item(window));
  }

  private item(window: Toplevel): SearchItem {
    const source = window.icon || window.windowIcon;
    return {
      key: `window:${window.id}`,
      title: window.title || window.name,
      description: window.name,
      icon: source ? { src: source, symbolic: false } : symbolIcon("application-x-executable"),
      preview: { kind: "window", toplevel: window.id },
      activate: () => {
        this.close();
        controlToplevel(window.id, "activate");
      },
    };
  }
}
