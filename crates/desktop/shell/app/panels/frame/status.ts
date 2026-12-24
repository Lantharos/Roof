import { batch, createMemo, createSignal } from "@lantharos/adler";

import { createPanel, opened, type Panel } from "./panel.ts";

type Page = "status" | "clock";

export const statusPanel = createPanel();
const [statusPage, selectPage] = createSignal<Page>("status");

function page(name: Page): Panel {
  const shown = createMemo(() => statusPanel.shown() && statusPage() === name);
  return {
    ...statusPanel,
    shown,
    close() {
      if (shown()) statusPanel.close();
    },
    toggle() {
      batch(() => {
        if (statusPage() === name || !opened(statusPanel)) statusPanel.toggle();
        selectPage(name);
      });
    },
    pull(progress) {
      batch(() => {
        selectPage(name);
        statusPanel.pull(progress);
      });
    },
  };
}

export { statusPage };
export const quick = page("status");
export const center = page("clock");
