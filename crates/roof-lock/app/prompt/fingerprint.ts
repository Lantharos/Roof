import { createEffect, feed } from "@lantharos/adler";

import type { Told } from "./conversation.ts";

interface Reading {
  state: string;
  password: boolean;
  unlocked: boolean;
}

const SAID: Record<string, string> = {
  scanning: "Touch the fingerprint reader",
  "retry-scan": "Scan your finger again",
  "swipe-too-short": "Swipe was too short, try again",
  "finger-not-centered": "Center your finger and try again",
  "remove-and-retry": "Lift your finger and try again",
  "no-match": "Fingerprint not recognized",
};

const reading = feed<Reading>("fingerprint");

export function fingerprintTold(): Told | null {
  const read = reading();
  if (!read) return null;
  if (read.state === "unavailable")
    return { text: read.password ? "Fingerprint isn’t available, enter your password" : "Fingerprint isn’t available", warning: true };
  const text = SAID[read.state];
  return text ? { text, warning: read.state === "no-match" } : null;
}

export function fingerprint(unlocked: () => void, refused: () => void) {
  createEffect(() => {
    const read = reading();
    if (read?.unlocked) unlocked();
    else if (read?.state === "no-match") refused();
  });
}
