import { createEffect, feed } from "@lantharos/adler";

import type { Told } from "./conversation.ts";

export interface Reading {
  enrolled: boolean;
  state: string;
  password: boolean;
  confirmed: boolean;
  lidClosed: boolean;
}

const SAID: Record<string, string> = {
  scanning: "Touch the fingerprint reader",
  "retry-scan": "Scan your finger again",
  "swipe-too-short": "Swipe was too short, try again",
  "finger-not-centered": "Center your finger and try again",
  "remove-and-retry": "Lift your finger and try again",
  "no-match": "Fingerprint not recognized",
};
const RETRIES = ["retry-scan", "swipe-too-short", "finger-not-centered", "remove-and-retry"];

export const reading = feed<Reading>("fingerprint");
export const isRetry = (state: string) => RETRIES.includes(state);

const unavailable = (password: boolean) => (password ? "Fingerprint isn’t available, enter your password" : "Fingerprint isn’t available");

/** What the reader asks for now, as a fingerprint way shows it. */
export function describeFingerprint(read: Reading): string {
  if (read.state === "preparing") return "Getting the sensor ready";
  if (read.state === "unavailable") return unavailable(read.password);
  return SAID[read.state] ?? "";
}

export function fingerprintTold(): Told | null {
  const read = reading();
  if (!read?.enrolled) return null;
  if (read.state === "unavailable") return { text: unavailable(read.password), warning: true };
  const text = SAID[read.state];
  return text ? { text, warning: read.state === "no-match" } : null;
}

export function fingerprint(confirmed: () => void, refused: () => void) {
  createEffect(() => {
    const read = reading();
    if (read?.confirmed) confirmed();
    else if (read?.state === "no-match") refused();
  });
}
