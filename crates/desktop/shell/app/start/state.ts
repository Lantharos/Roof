import { batch, createSignal } from "@lantharos/adler";

import { createPanel } from "../panels/frame/panel.ts";
import { textLine } from "../text/line.ts";

export type SessionAction = "lock" | "suspend" | "logout" | "restart" | "poweroff";

export const [category, setCategory] = createSignal("all");
export const searchLine = textLine({
  changed(text) {
    setCategory("all");
    setHighlighted(text ? 0 : -1);
    setScrolled(0);
  },
});
export const { text: query, set: setQuery } = searchLine;
export const folderLine = textLine({ maxLength: 80 });
export const [renaming, setRenaming] = createSignal(false);
export const [showingAll, setShowingAll] = createSignal(false);
export const [folder, setFolder] = createSignal<string | null>(null);
export const [powerOpen, setPowerOpen] = createSignal(false);
export const [highlighted, setHighlighted] = createSignal(-1);
export const [scrolled, setScrolled] = createSignal(0);
export const start = createPanel();
export const { shown: startShown, leaving: startLeaving, close: closeStart } = start;

export function resetStart() {
  batch(() => {
    setQuery("");
    setRenaming(false);
    setCategory("all");
    setShowingAll(false);
    setFolder(null);
    setPowerOpen(false);
    setHighlighted(-1);
    setScrolled(0);
  });
}
