import { feed, post } from "@lantharos/adler/shell";

const HALF_LIFE_SECONDS = 14 * 24 * 60 * 60;
const FORGOTTEN_BELOW = 0.1;
const REMEMBERED = 300;

type Launches = [count: number, lastSeconds: number];

const saved = feed<Record<string, Launches>>("launch-history");
let entries: Map<string, Launches> | undefined;
function history() {
  return entries ??= new Map(Object.entries(saved() ?? {}));
}

const nowSeconds = () => Math.round(Date.now() / 1000);
const decayed = ([count, lastSeconds]: Launches, now: number) => count * 0.5 ** ((now - lastSeconds) / HALF_LIFE_SECONDS);

export function launchWeigher(): (key: string) => number {
  const now = nowSeconds();
  return (key) => {
    const launches = history().get(key);
    return launches ? decayed(launches, now) : 0;
  };
}

export function recordLaunch(key: string) {
  const now = nowSeconds();
  const launches = history().get(key);
  history().set(key, [(launches ? decayed(launches, now) : 0) + 1, now]);
  entries = new Map(
    [...history()]
      .map(([entry, value]) => [entry, value, decayed(value, now)] as const)
      .filter(([, , weight]) => weight >= FORGOTTEN_BELOW)
      .sort((a, b) => b[2] - a[2])
      .slice(0, REMEMBERED)
      .map(([entry, value]) => [entry, value]),
  );
  post("start", { history: Object.fromEntries(entries) });
}

export const appKey = (id: string) => `app:${id.replace(/\.desktop$/, "")}.desktop`;
