import { symbol } from "@lantharos/adler";
import { app, feed, post } from "@lantharos/adler/shell";

export interface KeyringRequest {
  title?: string;
  body?: string;
  app?: string;
  icon?: string;
  fingerprint?: boolean;
  allow?: string;
  deny?: string;
  alternative?: string;
  single?: boolean;
  remember?: boolean;
  label?: string;
  warning?: string;
  numeric?: boolean;
  confirm?: boolean;
  mismatch?: string;
  continue?: string;
  cancel?: string;
  quality?: boolean;
}

export interface Asked {
  kind: "access" | "password";
  request: KeyringRequest;
  measured: boolean;
}

export interface KeyringPrompt extends Omit<Asked, "kind"> {
  kind: "keyring";
  shown: Asked["kind"];
}

export type KeyringUpdate = { retry: Asked } | { score: number } | { close: true };

export const updates = feed<KeyringUpdate>("keyring");

export type Said =
  | { allowed: true; remember: boolean }
  | { denied: true; remember: boolean }
  | { alternative: true }
  | { entered: string; remember: boolean }
  | { measure: string };

export const say = (said: Said) => post("say", said);

const DEFAULT_ICON = "dialog-password";

export function appPicture(request: KeyringRequest): string | null {
  if (!request.app) return null;
  const info = app(request.app);
  return info.file && info.icon ? info.icon : null;
}

export function iconOf(request: KeyringRequest): string {
  const name = (request.icon ?? "").replace(/-symbolic$/, "");
  return name && symbol(name) ? name : DEFAULT_ICON;
}
