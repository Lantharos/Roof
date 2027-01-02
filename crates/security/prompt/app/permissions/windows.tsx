import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { WindowCapturePrompt } from "../feeds.ts";
import { appName } from "./asker.tsx";

export function WindowCapture(props: { prompt: WindowCapturePrompt }) {
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      icon="media-record"
      title={t("window-capture-request", { app: appName(props.prompt.appId) })}
      description={t("window-capture-description")}
      choices={[
        { label: t("portal-deny"), pick: () => answer(false), suggested: true },
        { label: t("portal-allow"), pick: () => answer(true) },
      ]}
    />
  );
}
