import { after, batch, createSignal } from "@lantharos/adler";

export type SessionAction = "lock" | "suspend" | "logout" | "restart" | "poweroff";

const CLOSE_MS = 167;

export const [renaming, setRenaming] = createSignal<string | null>(null);
export const [category, setCategory] = createSignal("all");
export const [query, setQuery] = createSignal("");
export const [showingAll, setShowingAll] = createSignal(false);
export const [folder, setFolder] = createSignal<string | null>(null);
export const [powerOpen, setPowerOpen] = createSignal(false);
export const [highlighted, setHighlighted] = createSignal(-1);
export const [scrolled, setScrolled] = createSignal(0);
export const [startShown, setStartShown] = createSignal(false);
export const [startLeaving, setStartLeaving] = createSignal(false);

let finishClosing = () => {};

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

export function showStart() {
  finishClosing();
  finishClosing = () => {};
  if (startLeaving()) {
    setStartShown(false);
    setStartLeaving(false);
  }
  setStartShown(true);
}

export function closeStart() {
  if (!startShown() || startLeaving()) return;
  setStartLeaving(true);
  finishClosing = after(CLOSE_MS, () => {
    finishClosing = () => {};
    batch(() => {
      setStartShown(false);
      setStartLeaving(false);
    });
  });
}
