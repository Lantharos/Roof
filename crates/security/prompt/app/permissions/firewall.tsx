import { post } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { FirewallPrompt } from "../feeds.ts";
import { appKnown, appName, appPicture } from "./asker.tsx";

export function Firewall(props: { prompt: FirewallPrompt }) {
  const { prompt } = props;
  const isApp = prompt.listener === "app" && appKnown(prompt.id);
  const name = isApp ? appName(prompt.id) : prompt.id;
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      picture={isApp ? appPicture(prompt.id) : undefined}
      icon={isApp ? "application-x-executable" : "utilities-terminal"}
      title={t("firewall-app-title", { app: name })}
      description={t("firewall-app-body", { app: name })}
      choices={[
        { label: t("portal-deny"), pick: () => answer(false), suggested: true },
        { label: t("portal-allow"), pick: () => answer(true) },
      ]}
      preferred={0}
    />
  );
}
