import { held } from "../../extensions/state.ts";
import { after, batch, createEffect, createSignal, untrack } from "@lantharos/adler";
import { post, toplevels } from "@lantharos/adler/shell";

import { desktop, locked } from "../../feeds.ts";
import { bare } from "../../taskbar/dock/groups.ts";
import { CRITICAL, expire, LOW, notices, see, sharing, type Notice } from "./store.ts";

const NOTIFICATION_TIMEOUT = 4000;
const MAX_BANNERS = 4;
const MAX_WAITING = 3;
const LEAVE_MS = 167;

export interface Banner {
  id: number;
  leaving: boolean;
}

const [banners, setBanners] = createSignal<Banner[]>([]);
const [focused, setFocused] = createSignal<number | null>(null);
const [editing, setEditing] = createSignal<number | null>(null);
const [blocked, setBlocked] = createSignal(false);
const seen = new Map<number, number>();
const timers = new Map<number, () => void>();
const looked = new Set<number>();
let waiting: number[] = [];
let hovered = false;

export { banners, editing, focused };

const showing = () => untrack(banners).filter((banner) => !banner.leaving);
const noticeOf = (id: number) => untrack(notices)?.find((notice) => notice.id === id);

function quietAllows(notice: Notice): boolean {
  if ((untrack(desktop)?.showBanners ?? true) && !held(notice.name)) return true;
  return notice.duringQuiet === "always" || (notice.duringQuiet === "urgent" && notice.urgency === CRITICAL);
}

function bannerAllowed(notice: Notice): boolean {
  return notice.enabled && notice.urgency !== LOW && (notice.banners || notice.urgency === CRITICAL) && quietAllows(notice);
}

const playingFullscreenGame = () => untrack(() => toplevels().some((window) => window.activated && window.fullscreen && window.game));
const busy = () => untrack(sharing) || playingFullscreenGame();

function chime(notice: Notice) {
  if (!notice.sound || untrack(locked) || busy()) return;
  if (!quietAllows(notice)) return;
  post("chime", { notification: notice.sound, sender: soundSender(notice) });
}

function soundSender(notice: Notice) {
  if (!notice.soundSender) return null;
  const { pid, names } = notice.soundSender;
  const windows = untrack(() => toplevels().filter((window) => bare(window.appId) === bare(notice.app)).map((window) => window.pid));
  const pids = [pid, ...windows].filter((pid): pid is number => pid !== null && pid > 1);
  return { pids, names };
}

function stopTimer(id: number) {
  timers.get(id)?.();
  timers.delete(id);
}

function startTimer(id: number) {
  stopTimer(id);
  if (hovered || untrack(focused) === id || untrack(editing) === id || noticeOf(id)?.urgency === CRITICAL) return;
  timers.set(id, after(NOTIFICATION_TIMEOUT, () => hide(id)));
}

export function focusBanner() {
  const newest = showing().at(-1);
  if (!newest || untrack(editing) !== null) return;
  const previous = untrack(focused);
  stopTimer(newest.id);
  setFocused(newest.id);
  if (previous !== null && previous !== newest.id) startTimer(previous);
}

export function blurBanner() {
  const previous = untrack(focused);
  setFocused(null);
  if (previous !== null) startTimer(previous);
}

export function editBanner(id: number | null) {
  if (id !== null) blurBanner();
  const previous = untrack(editing);
  if (previous === id) return;
  setEditing(id);
  if (id !== null) stopTimer(id);
  if (previous !== null) startTimer(previous);
}

function hide(id: number) {
  if (untrack(focused) === id) setFocused(null);
  if (untrack(editing) === id) setEditing(null);
  stopTimer(id);
  looked.delete(id);
  setBanners(untrack(banners).map((banner) => (banner.id === id ? { ...banner, leaving: true } : banner)));
  after(LEAVE_MS, () => {
    setBanners(untrack(banners).filter((banner) => banner.id !== id || !banner.leaving));
    if (!untrack(banners).length) hovered = false;
    const notice = noticeOf(id);
    const replaced = waiting.includes(id) || showing().some((banner) => banner.id === id);
    if (notice && !replaced && (notice.transient || !notice.keep)) expire(id);
    showWaiting();
  });
}

function showWaiting() {
  if (untrack(blocked)) return;
  while (waiting.length && showing().length < MAX_BANNERS) {
    const id = waiting.shift()!;
    if (!noticeOf(id)) continue;
    setBanners([...untrack(banners).filter((banner) => banner.id !== id), { id, leaving: false }]);
    see([id]);
    startTimer(id);
  }
}

function arrive(notice: Notice) {
  if (!bannerAllowed(notice)) {
    if (!notice.keep || notice.transient) expire(notice.id);
    return;
  }
  if (showing().some((banner) => banner.id === notice.id)) return startTimer(notice.id);
  if (waiting.includes(notice.id)) return;
  const full = waiting.length + showing().length >= MAX_BANNERS + MAX_WAITING;
  if (full && notice.urgency !== CRITICAL) {
    if (!notice.keep || notice.transient) expire(notice.id);
    return;
  }
  waiting.push(notice.id);
  waiting.sort((a, b) => (noticeOf(b)?.urgency ?? 0) - (noticeOf(a)?.urgency ?? 0));
  showWaiting();
}

createEffect(() => {
  const current = notices() ?? [];
  untrack(() =>
    batch(() => {
      const present = new Set(current.map((notice) => notice.id));
      const allowed = new Set(current.filter(bannerAllowed).map((notice) => notice.id));
      for (const banner of showing()) if (!allowed.has(banner.id)) hide(banner.id);
      waiting = waiting.filter((id) => allowed.has(id));
      for (const id of seen.keys()) if (!present.has(id)) seen.delete(id);
      for (const notice of current) {
        if (!notice.enabled) {
          expire(notice.id);
          continue;
        }
        if (seen.get(notice.id) === notice.revision) continue;
        seen.set(notice.id, notice.revision);
        if (notice.restored) continue;
        chime(notice);
        if (blocked()) {
          if (notice.transient || !notice.keep) expire(notice.id);
          continue;
        }
        arrive(notice);
      }
    }),
  );
});

export function blockBanners(block: boolean) {
  setBlocked(block);
  if (!block) return showWaiting();
  waiting = [];
  for (const banner of showing()) hide(banner.id);
}

export function hoverBanner(id: number, inside: boolean) {
  if (inside) looked.add(id);
}

export function hoverStack(inside: boolean) {
  hovered = inside;
  for (const banner of showing()) {
    if (inside || untrack(focused) === banner.id || untrack(editing) === banner.id) stopTimer(banner.id);
    else if (looked.has(banner.id)) hide(banner.id);
    else startTimer(banner.id);
  }
}

export function closeBanner(id: number) {
  hide(id);
}
