import { createSignal } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Field } from "../../../../../app/sign-in/field.tsx";
import { Dialog } from "../dialog.tsx";
import { Row } from "../portal/rows.tsx";

export interface MountPrompt {
  kind: "mount";
  message: string;
  flags?: number;
  remember?: boolean;
  user?: string;
  domain?: string;
  choices?: string[];
  apps?: string[];
}

export function Mount({ prompt }: { prompt: MountPrompt }) {
  const [title, ...body] = prompt.message.split("\n");
  const flags = prompt.flags ?? 0;
  const [reveal, show] = createSignal(false);
  const [active, focus] = createSignal(0);
  const [anonymous, guest] = createSignal(false);
  const [remember, save] = createSignal(prompt.remember ?? false);
  const [hidden, hide] = createSignal(false);
  const [system, boot] = createSignal(false);
  const fields = [
    { flag: 2, name: "username", label: t("network-agent-username"), value: prompt.user },
    { flag: 4, name: "domain", label: t("mount-domain") },
    { flag: 1, name: "password", label: t("network-agent-password") },
    { flag: 32, name: "pim", label: t("mount-pim") },
  ].filter(f => flags & f.flag).map(f => {
    const [value, set] = createSignal(("value" in f ? f.value : undefined) ?? (f.name === "domain" ? prompt.domain : "") ?? "");
    return { ...f, value, set };
  });
  const cancel = () => post("answer", {});
  const submit = () => post("answer", { accepted: true, anonymous: anonymous(), remember: remember(), hidden_volume: hidden(), system_volume: system(),
    ...!anonymous() && Object.fromEntries(fields.map(f => [f.name, f.name === "pim" ? Number(f.value()) : f.value()])) });
  return (
    <Dialog title={title || t("mount-title")} description={[...body, ...(prompt.apps ?? [])].join("\n")} icon="drive-harddisk" size="roomy" dismiss={cancel}
      choices={prompt.choices?.map((label, choice, { length }) => ({label, pick: () => post("answer", { choice }), suggested: choice === length - 1})) ?? [
        {label: t("portal-cancel"),pick: cancel}, {label: t("mount-unlock"),suggested: true,pick: submit},
      ]}
      takesKey={key => {
        const field = fields[active()];
        if (!field || anonymous()) return false;
        if (key.key === "Tab") focus((active() + (key.shift ? -1 : 1) + fields.length) % fields.length);
        else if (key.key === "BackSpace") field.set(key.ctrl ? "" : [...field.value()].slice(0,-1).join(""));
        else if (key.ctrl && key.key === "u") field.set("");
        else if (!key.alt && !key.ctrl && !key.logo && key.text && /^\P{C}+$/u.test(key.text) && (field.name !== "pim" || /^\d+$/.test(key.text))) field.set(field.value()+key.text);
        else return false;
        return true;
      }}>
      {!!(flags & 16) && <Row title={t("mount-guest")} checks chosen={anonymous} onClick={() => guest(!anonymous())} />}
      {() => !anonymous() && fields.map((field,i) => (
        <view class="w-full flex">
          <Field wide hint={() => field.label} text={field.value} focused={() => active()===i} focus={() => focus(i)} revealed={reveal} reveal={() => show(!reveal())} secret={() => field.name==="password"} submit={submit} waiting={() => false} offset={() => 0} />
        </view>
      ))}
      {!!(flags & 32) && <Row title={t("mount-hidden")} checks chosen={hidden} onClick={() => hide(!hidden())} />}
      {!!(flags & 32) && <Row title={t("mount-system")} checks chosen={system} onClick={() => boot(!system())} />}
      {!!(flags & 8) && <Row title={t("mount-remember")} checks chosen={remember} onClick={() => save(!remember())} />}
    </Dialog>
  );
}
