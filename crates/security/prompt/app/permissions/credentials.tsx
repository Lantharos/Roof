import { createSignal } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Field } from "../../../../../app/sign-in/field.tsx";
import { Dialog } from "../dialog.tsx";
import { Row } from "../portal/rows.tsx";

interface Input {
  name: string;
  label?: string;
  value?: string;
  kind: "password" | "text" | "choice";
  choices?: { name: string; label: string }[];
  optional?: boolean;
}

export interface CredentialsPrompt {
  kind: "credentials";
  network: string;
  method: string;
  fields: Input[];
  type?: string;
  identity?: string;
  message?: string;
  error?: string;
  host?: string;
  reason?: string;
  fingerprint?: string;
  rejected?: boolean;
}

function hint(field: Input) {
  if (field.label) return field.label;
  switch (field.name) {
    case "pin": return t("network-agent-pin");
    case "service": return t("network-agent-service");
    case "username": return t("network-agent-username");
    case "private-key-password":
    case "phase2-private-key-password": return t("network-agent-private-key-password");
    case "psk":
    case "password": return t("network-agent-password");
    default: return field.name.replaceAll("-", " ");
  }
}

function description(prompt: CredentialsPrompt) {
  const networkName = prompt.network;
  if (prompt.method === "post") return prompt.rejected ? t("post-pin-wrong") : "";
  if (prompt.type === "certificate") {
    return t("vpn-certificate-untrusted", { host: prompt.host ?? "", reason: prompt.reason ?? "", fingerprint: prompt.fingerprint ?? "" }) + " " + t("vpn-certificate-warning");
  }
  if (prompt.message || prompt.error) return [prompt.message, prompt.error].filter(Boolean).join(" ");
  if (prompt.fields[0]?.name === "pin") return t("network-agent-pin-body");
  if (["wpa-psk","wpa-none","sae","none"].includes(prompt.method)) return t(prompt.rejected ? "network-agent-wifi-rejected" : "network-agent-wifi-secrets", { networkName });
  return t("network-agent-password-required", { networkName });
}

export function Credentials(props: { prompt: CredentialsPrompt }) {
  const { fields, method, identity } = props.prompt;
  const [active, focus] = createSignal(Math.max(0, fields.findIndex((f) => f.kind === "password")));
  const inputs = fields.map((field, index) => {
    const [value, set] = createSignal(field.value || field.choices?.[0]?.name || "");
    const [revealed, reveal] = createSignal(false);
    const cycle = (step: number) => {
      const choices = field.choices;
      if (!choices?.length) return;
      const next = choices.findIndex((c) => c.name === value()) + step;
      set(choices[(next + choices.length) % choices.length]!.name);
    };
    return { field, index, value, set, revealed, reveal, cycle };
  });
  const enabled = () => inputs.every(({ field, value }) => {
    if (field.optional) return true;
    if (method === "wpa-psk" || method === "wpa-none") return (value().length >= 8 && value().length <= 63) || /^[a-f\d]{64}$/i.test(value());
    return value().length > 0;
  });
  const submit = () => {
    if (enabled()) post("answer", { values: Object.fromEntries(inputs.map(({field, value}) => [field.name, value()])) });
  };
  const certificate = props.prompt.type === "certificate";
  return (
    <Dialog
      icon={method === "post" ? "document-send" : method === "vpn" ? "network-vpn" : "network-wireless"}
      title={method === "post" ? t("post-pin-title", {device: props.prompt.network}) : method === "vpn" ? t("network-agent-vpn-title") : fields[0]?.name === "pin" ? t("network-agent-pin-title") : t("network-agent-auth-required")}
      description={description(props.prompt)}
      size="roomy"
      choices={[
        { label: t("network-agent-cancel"), pick: () => post("answer", {}) },
        { label: method === "post" ? t("post-send") : certificate ? t("vpn-certificate-connect") : t("network-agent-connect"), suggested: !certificate, enabled, pick: submit },
      ]}
      takesKey={(key) => {
        const selected = inputs[active()];
        if (!selected) return false;
        const { field, value, set, cycle } = selected;
        if (key.key === "Tab") focus((active() + (key.shift ? -1 : 1) + inputs.length) % inputs.length);
        else if (field.choices) {
          if (key.key === "Left" || key.key === "Up") cycle(-1);
          else if (key.key === "Right" || key.key === "Down" || key.key === "space") cycle(1);
          else return false;
        } else if (key.key === "BackSpace") set(key.ctrl ? "" : [...value()].slice(0, -1).join(""));
        else if (key.ctrl && key.key === "u") set("");
        else if (!key.ctrl && !key.alt && !key.logo && key.text && /^\P{C}+$/u.test(key.text)) set(value() + key.text);
        else return false;
        return true;
      }}
    >
      {identity && <Row title={identity} />}
      {inputs.map(({ field, index, value, revealed, reveal, cycle }) => field.choices ? (
        () => <Row title={hint(field)} subtitle={field.choices?.find((choice) => choice.name === value())?.label ?? value()} onClick={() => {focus(index);cycle(1);}} />
      ) : (
        <view class="w-full flex">
          <Field wide text={value} focused={() => active() === index} focus={() => focus(index)} hint={() => hint(field)} secret={() => field.kind === "password"} revealed={revealed}
            waiting={() => false} offset={() => 0} reveal={() => reveal(!revealed())} submit={submit} />
        </view>
      ))}
    </Dialog>
  );
}
