import { held } from "../../extensions/state.ts";
import { after, batch, createEffect, createSignal, post, toplevels, untrack } from "@lantharos/adler";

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
const [blocked, setBlocked] = createSignal(false);
const seen = new Map<number, number>();
const timers = new Map<number, () => void>();
const looked = new Set<number>();
let waiting: number[] = [];
let hovered = false;

export { banners };

const showing = () => untrack(banners).filter((banner) => !banner.leaving);
const noticeOf = (id: number) => untrack(notices)?.find((notice) => notice.id === id);

function bannerAllowed(notice: Notice): boolean {
  if (notice.urgency === LOW) return false;
  return ((untrack(desktop)?.showBanners ?? true) && !held(notice.name)) || notice.urgency === CRITICAL;
}

const playingFullscreenGame = () => untrack(toplevels).some((window) => window.activated && window.fullscreen && window.game);
const busy = () => untrack(sharing) || playingFullscreenGame();

function chime(notice: Notice) {
  if (!notice.sound || untrack(locked) || busy()) return;
  if (!((untrack(desktop)?.showBanners ?? true) && !held(notice.name)) && notice.urgency !== CRITICAL) return;
  post("chime", { notification: notice.sound, sender: soundSender(notice) });
}

function soundSender(notice: Notice) {
  if (!notice.soundSender) return null;
  const { pid, names } = notice.soundSender;
  const windows = untrack(toplevels).filter((window) => bare(window.appId) === bare(notice.app));
  const pids = [pid, ...windows.map((window) => window.pid)].filter((pid): pid is number => pid !== null && pid > 1);
  return { pids, names };
}

function stopTimer(id: number) {
  timers.get(id)?.();
  timers.delete(id);
}

function startTimer(id: number) {
  stopTimer(id);
  if (hovered || noticeOf(id)?.urgency === CRITICAL) return;
  timers.set(id, after(NOTIFICATION_TIMEOUT, () => hide(id)));
}

function hide(id: number) {
  stopTimer(id);
  looked.delete(id);
  setBanners(untrack(banners).map((banner) => (banner.id === id ? { ...banner, leaving: true } : banner)));
  after(LEAVE_MS, () => {
    setBanners(untrack(banners).filter((banner) => banner.id !== id));
    if (noticeOf(id)?.transient) expire(id);
    showWaiting();
  });
}

function showWaiting() {
  if (untrack(blocked)) return;
  while (waiting.length && showing().length < MAX_BANNERS) {
    const id = waiting.shift()!;
    if (!noticeOf(id)) continue;
    setBanners([...untrack(banners), { id, leaving: false }]);
    see([id]);
    startTimer(id);
  }
}

function arrive(notice: Notice) {
  if (!bannerAllowed(notice)) return;
  if (showing().some((banner) => banner.id === notice.id)) return startTimer(notice.id);
  if (waiting.includes(notice.id)) return;
  const full = waiting.length + showing().length >= MAX_BANNERS + MAX_WAITING;
  if (full && notice.urgency !== CRITICAL) return;
  waiting.push(notice.id);
  waiting.sort((a, b) => (noticeOf(b)?.urgency ?? 0) - (noticeOf(a)?.urgency ?? 0));
  showWaiting();
}

createEffect(() => {
  const current = notices() ?? [];
  untrack(() =>
    batch(() => {
      const present = new Set(current.map((notice) => notice.id));
      for (const banner of showing()) if (!present.has(banner.id)) hide(banner.id);
      waiting = waiting.filter((id) => present.has(id));
      for (const id of seen.keys()) if (!present.has(id)) seen.delete(id);
      for (const notice of current) {
        if (seen.get(notice.id) === notice.revision) continue;
        seen.set(notice.id, notice.revision);
        chime(notice);
        if (blocked() && !notice.transient) continue;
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
    if (inside) stopTimer(banner.id);
    else if (looked.has(banner.id)) hide(banner.id);
    else startTimer(banner.id);
  }
}

export function closeBanner(id: number) {
  hide(id);
}
