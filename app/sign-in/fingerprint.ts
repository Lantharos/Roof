import { createEffect } from "@lantharos/adler";
import { feed } from "@lantharos/adler/shell";

import { t } from "../i18n/index.ts";
import type { Told } from "./conversation.ts";

export interface Reading {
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

/** What the reader has to say while another way is shown. */
export function fingerprintTold(): Told | null {
  const read = reading();
  if (!read || ["idle", "preparing", "scanning", "match"].includes(read.state)) return null;
  return { text: describeFingerprint(read), warning: !isRetry(read.state) };
}

export function fingerprint(confirmed: () => void, refused: () => void) {
  createEffect(() => {
    const read = reading();
    if (read?.confirmed) confirmed();
    else if (read?.state === "no-match") refused();
  });
}
