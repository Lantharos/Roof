import { createSignal } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Field } from "../../../../../app/sign-in/field.tsx";
import { Dialog } from "../dialog.tsx";
import { named, Row } from "./rows.tsx";

export interface LauncherPrompt {
  kind: "launcher";
  appId: string;
  site: string;
  editable: boolean;
  name: string;
}

export function Launcher(props: { prompt: LauncherPrompt }) {
  const { site, name, appId, editable } = props.prompt;
  const [text, setText] = createSignal(name);
  const enabled = () => !!text().trim();
  const submit = () => enabled() && post("answer", { name: text().trim() });
  return (
    <Dialog
      icon="list-add"
      title={site ? t("portal-launcher-website-title") : t("portal-launcher-title")}
      description={site ? t("portal-launcher-website-description", { site }) : t("portal-launcher-description", { appName: named(appId).subject })}
      choices={[
        { label: t("portal-cancel"), pick: () => post("answer", {}) },
        { label: t("portal-launcher-add"), suggested: true, enabled, pick: submit },
      ]}
      takesKey={(key) => {
        if (!editable) return false;
        if (key.key === "BackSpace") setText(key.ctrl ? "" : [...text()].slice(0, -1).join(""));
        else if (key.ctrl && key.key === "u") setText("");
        else if (!key.ctrl && !key.alt && !key.logo && key.text && /^\P{C}+$/u.test(key.text)) setText(text() + key.text);
        else return false;
        return true;
      }}
    >
      {editable ? (
        <view class="w-full flex">
          <Field wide text={text} hint={() => t("portal-launcher-name")} secret={() => false} revealed={() => true} waiting={() => false} offset={() => 0} reveal={() => {}} submit={submit} />
        </view>
      ) : <Row title={name} />}
    </Dialog>
  );
}
