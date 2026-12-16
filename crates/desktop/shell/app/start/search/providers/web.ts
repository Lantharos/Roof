import { t } from "../../../../../../../app/i18n/index.ts";
import { open } from "@lantharos/adler";

import { desktop } from "../../../feeds.ts";
import { symbolIcon } from "../icons.ts";
import type { SearchItem } from "../item.ts";

export const WEB_ENGINES = {
  duckduckgo: { name: "DuckDuckGo", address: "https://duckduckgo.com/?q=" },
  google: { name: "Google", address: "https://www.google.com/search?q=" },
  bing: { name: "Bing", address: "https://www.bing.com/search?q=" },
  brave: { name: "Brave Search", address: "https://search.brave.com/search?q=" },
  ecosia: { name: "Ecosia", address: "https://www.ecosia.org/search?q=" },
  startpage: { name: "Startpage", address: "https://www.startpage.com/do/search?q=" },
  kagi: { name: "Kagi", address: "https://kagi.com/search?q=" },
} satisfies Record<string, { name: string; address: string }>;

type WebEngine = keyof typeof WEB_ENGINES;

export function webItem(text: string, close: () => void): SearchItem {
  const engine = WEB_ENGINES[(desktop()?.webEngine ?? "duckduckgo") as WebEngine] ?? WEB_ENGINES.duckduckgo;
  return {
    key: "web",
    title: t("start-search-web", { query: text }),
    description: engine.name,
    icon: symbolIcon("web-browser"),
    activate: () => {
      close();
      open(`${engine.address}${encodeURIComponent(text)}`);
    },
  };
}
