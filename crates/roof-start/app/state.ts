import { createSignal } from "@lantharos/adler";

export type SessionAction = "lock" | "suspend" | "logout" | "restart" | "poweroff";

export const [query, setQuery] = createSignal("");
export const [showingAll, setShowingAll] = createSignal(false);
export const [folder, setFolder] = createSignal<string | null>(null);
export const [powerOpen, setPowerOpen] = createSignal(false);
export const [confirming, setConfirming] = createSignal<SessionAction | null>(null);
export const [highlighted, setHighlighted] = createSignal(-1);
export const [scrolled, setScrolled] = createSignal(0);
