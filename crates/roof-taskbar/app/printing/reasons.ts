export const CONNECTING = "connecting-to-device";

export interface Problem {
  reason: string;
  text: string;
  serious: boolean;
}

const KNOWN: [string, string][] = [
  ["media-empty", "Out of paper"],
  ["media-needed", "Out of paper"],
  ["media-jam", "Paper is jammed"],
  ["media-low", "Paper is running low"],
  ["toner-empty", "Out of toner"],
  ["toner-low", "Toner is low"],
  ["marker-supply-empty", "Out of ink"],
  ["marker-supply-low", "Ink is low"],
  ["marker-waste-full", "The ink waste tank is full"],
  ["marker-waste-almost-full", "The ink waste tank is full"],
  ["door-open", "A door is open"],
  ["cover-open", "The cover is open"],
  ["input-tray-missing", "A paper tray is missing"],
  ["offline", "The printer is offline"],
  ["shutdown", "The printer is offline"],
  ["paused", "The printer is paused"],
  ["cups-missing-filter", "This printer needs a driver Luft doesn’t have"],
];
const QUIET = ["none", CONNECTING];
const REPORTED = ["offline"];
const SEVERITY = /-(report|warning|error)$/;

const severity = (reason: string) => reason.match(SEVERITY)?.[1] ?? "error";

export function problems(reasons: string[]): Problem[] {
  return reasons
    .flatMap((reason) => {
      const base = reason.replace(SEVERITY, "");
      if (QUIET.includes(base) || (severity(reason) === "report" && !REPORTED.includes(base))) return [];
      const known = KNOWN.find(([prefix]) => base === prefix);
      if (!known && (base.startsWith("cups-") || base.startsWith("com.apple."))) return [];
      const serious = severity(reason) === "error" && !base.endsWith("-low");
      return [{ reason, text: known?.[1] ?? "The printer needs attention", serious }];
    })
    .filter((problem, index, all) => all.findIndex((other) => other.text === problem.text) === index);
}

export const connecting = (reasons: string[]) => reasons.some((reason) => reason.startsWith(CONNECTING));
