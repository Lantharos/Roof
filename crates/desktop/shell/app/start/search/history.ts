const HALF_LIFE_SECONDS = 14 * 24 * 60 * 60;
const FORGOTTEN_BELOW = 0.1;
const REMEMBERED = 300;

type Launches = [count: number, lastSeconds: number];

let entries = new Map<string, Launches>();

const nowSeconds = () => Math.round(Date.now() / 1000);
const decayed = ([count, lastSeconds]: Launches, now: number) => count * 0.5 ** ((now - lastSeconds) / HALF_LIFE_SECONDS);

export function launchWeigher(): (key: string) => number {
  const now = nowSeconds();
  return (key) => {
    const launches = entries.get(key);
    return launches ? decayed(launches, now) : 0;
  };
}

export function recordLaunch(key: string) {
  const now = nowSeconds();
  const launches = entries.get(key);
  entries.set(key, [(launches ? decayed(launches, now) : 0) + 1, now]);
  entries = new Map(
    [...entries]
      .map(([entry, value]) => [entry, value, decayed(value, now)] as const)
      .filter(([, , weight]) => weight >= FORGOTTEN_BELOW)
      .sort((a, b) => b[2] - a[2])
      .slice(0, REMEMBERED)
      .map(([entry, value]) => [entry, value]),
  );
}

export const appKey = (id: string) => `app:${id.replace(/\.desktop$/, "")}.desktop`;
