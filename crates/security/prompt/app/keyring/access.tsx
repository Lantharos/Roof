import { createSignal } from "@lantharos/adler";

import { Checkbox } from "../../../../../app/controls/checkbox.tsx";
import { t } from "../../../../../app/i18n/index.ts";
import type { Choice } from "../dialog.tsx";
import { say, type KeyringRequest } from "./request.ts";

/**
 * Asks whether an app may use a saved secret, or to confirm something, with
 * the fingerprint reader answering instead of Allow when it can.
 */
export function accessParts(request: KeyringRequest) {
  const [remember, setRemember] = createSignal(true);
  const remembered = () => !!request.remember && remember();
  const choices: Choice[] = [
    ...(request.alternative ? [{ label: request.alternative, pick: () => say({ alternative: true }) }] : []),
    ...(request.single ? [] : [{ label: request.deny || t("keyring-deny"), pick: () => say({ denied: true, remember: remembered() }), suggested: true }]),
    ...(request.fingerprint ? [] : [{ label: request.allow || t("keyring-allow"), pick: () => say({ allowed: true, remember: remembered() }), suggested: request.single }]),
  ];
  const body = (request.fingerprint || request.remember) && (
    <view class="flex-col gap-2">
      {request.fingerprint && <view class="text-sm font-medium text-ink-78">{t("keyring-fingerprint-allow")}</view>}
      {request.remember && <Checkbox label={t("keyring-remember-for-app")} checked={remember} toggle={() => setRemember(!remember())} />}
    </view>
  );
  return { choices, body };
}
