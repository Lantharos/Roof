import { batch, createSignal } from "@lantharos/adler";

import { createPanel } from "../panels/frame/panel.ts";

export type SessionAction = "lock" | "suspend" | "logout" | "restart" | "poweroff";

export const [renaming, setRenaming] = createSignal<string | null>(null);
export const [category, setCategory] = createSignal("all");
export const [query, setQuery] = createSignal("");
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
    setRenaming(null);
    setCategory("all");
    setShowingAll(false);
    setFolder(null);
    setPowerOpen(false);
    setHighlighted(-1);
    setScrolled(0);
  });
}
