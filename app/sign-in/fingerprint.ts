import { createEffect, feed } from "@lantharos/adler";

import { t } from "../i18n/index.ts";
import type { Told } from "./conversation.ts";

export interface Reading {
  enrolled: boolean;
  state: string;
  password: boolean;
  confirmed: boolean;
  lidClosed: boolean;
}

const SAID: Record<string, string> = {
  scanning: "fingerprint-scanning",
  "retry-scan": "fingerprint-retry-scan",
  "swipe-too-short": "fingerprint-swipe-too-short",
  "finger-not-centered": "fingerprint-finger-not-centered",
  "remove-and-retry": "fingerprint-remove-and-retry",
  "no-match": "fingerprint-not-recognized",
};
const RETRIES = ["retry-scan", "swipe-too-short", "finger-not-centered", "remove-and-retry"];

export const reading = feed<Reading>("fingerprint");
export const isRetry = (state: string) => RETRIES.includes(state);

const unavailable = (password: boolean) => (password ? t("fingerprint-unavailable") : t("fingerprint-unavailable-no-password"));

/** What the reader asks for now, as a fingerprint way shows it. */
export function describeFingerprint(read: Reading): string {
  if (read.state === "preparing") return t("fingerprint-preparing");
  if (read.state === "unavailable") return unavailable(read.password);
  const said = SAID[read.state];
  return said ? t(said) : "";
}

export function fingerprintTold(): Told | null {
  const read = reading();
  if (!read?.enrolled) return null;
  if (read.state === "unavailable") return { text: unavailable(read.password), warning: true };
  const said = SAID[read.state];
  return said ? { text: t(said), warning: read.state === "no-match" } : null;
}

export function fingerprint(confirmed: () => void, refused: () => void) {
  createEffect(() => {
    const read = reading();
    if (read?.confirmed) confirmed();
    else if (read?.state === "no-match") refused();
  });
}
