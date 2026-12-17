import { createSignal, post } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Field } from "../../../../../app/sign-in/field.tsx";
import { Dialog } from "../dialog.tsx";
import type { WifiPrompt } from "../feeds.ts";

export function Wifi(props: { prompt: WifiPrompt }) {
  const { network, method, rejected } = props.prompt;
  const [text, setText] = createSignal("");
  const [revealed, setRevealed] = createSignal(false);
  const enabled = () => {
    const password = text();
    if (method === "none" || method === "sae") return password.length > 0;
    return (password.length >= 8 && password.length <= 63) || /^[a-f\d]{64}$/i.test(password);
  };
  const submit = () => {
    if (enabled()) post("answer", { password: text() });
  };

  return (
    <Dialog
      icon="network-wireless"
      title={t("network-agent-auth-required")}
      description={t(rejected ? "network-agent-wifi-rejected" : "network-agent-wifi-secrets", { networkName: network })}
      size="roomy"
      choices={[
        { label: t("network-agent-cancel"), pick: () => post("answer", {}) },
        { label: t("network-agent-connect"), suggested: true, enabled, pick: submit },
      ]}
      takesKey={(key) => {
        if (key.key === "BackSpace") setText(key.ctrl ? "" : [...text()].slice(0, -1).join(""));
        else if (key.ctrl && key.key === "u") setText("");
        else if (!key.ctrl && !key.alt && !key.logo && key.text && /^\P{C}+$/u.test(key.text)) setText(text() + key.text);
        else return false;
        return true;
      }}
    >
      <view class="w-full flex">
        <Field wide text={text} hint={() => t("network-agent-password")} secret={() => true} revealed={revealed}
          waiting={() => false} offset={() => 0} reveal={() => setRevealed(!revealed())} submit={submit} />
      </view>
    </Dialog>
  );
}
