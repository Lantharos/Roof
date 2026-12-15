import { isWay, type Way } from "./words.ts";

/** The ways that work now: a closed lid hides the fingerprint reader. */
export const usableWays = (ways: Way[], lidClosed: boolean) => ways.filter((way) => way !== "fingerprint" || !lidClosed);

export const knownWays = (ways: string[]) => ways.filter(isWay);

/**
 * The way to open on: the one used last unless that was the password and
 * something better is there, else the best one.
 */
export function pickWay(ways: Way[], lidClosed: boolean, remembered: Way | null = null): Way {
  const usable = usableWays(ways, lidClosed);
  const choices = usable.length ? usable : ways;
  if (remembered && remembered !== "password" && choices.includes(remembered)) return remembered;
  return choices[0] ?? "password";
}
