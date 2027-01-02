import { app, post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { ShortcutsPrompt } from "../feeds.ts";

function holder(prompt: ShortcutsPrompt): string {
  const name = prompt.appId && app(prompt.appId).name;
  if (name) return t("inhibit-shortcuts-app", { appName: name });
  return prompt.title ? t("inhibit-shortcuts-titled-app", { title: prompt.title }) : t("inhibit-shortcuts-unknown-app");
}

export function Inhibit(props: { prompt: ShortcutsPrompt }) {
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      icon="input-keyboard"
      title={t("inhibit-shortcuts-title")}
      description={`${holder(props.prompt)} ${t("shortcuts-restore")}`}
      choices={[
        { label: t("inhibit-shortcuts-deny"), pick: () => answer(false) },
        { label: t("inhibit-shortcuts-allow"), pick: () => answer(true) },
      ]}
    />
  );
}
