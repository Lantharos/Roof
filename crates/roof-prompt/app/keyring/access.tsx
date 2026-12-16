import { createSignal } from "@lantharos/adler";

import { Checkbox } from "../../../../app/checkbox.tsx";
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
    ...(request.single ? [] : [{ label: request.deny || "Don’t allow", pick: () => say({ denied: true, remember: remembered() }) }]),
    ...(request.fingerprint ? [] : [{ label: request.allow || "Allow", pick: () => say({ allowed: true, remember: remembered() }), suggested: true }]),
  ];
  const body = (request.fingerprint || request.remember) && (
    <view class="flex-col gap-2">
      {request.fingerprint && <view class="text-sm font-medium text-ink-78">Touch the fingerprint reader to allow</view>}
      {request.remember && <Checkbox label="Remember for this app" checked={remember} toggle={() => setRemember(!remember())} />}
    </view>
  );
  return { choices, body };
}
