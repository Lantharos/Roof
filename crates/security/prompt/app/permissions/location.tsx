import { post } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { LocationPrompt } from "../feeds.ts";
import { appName } from "./asker.tsx";

export function Location(props: { prompt: LocationPrompt }) {
  const { prompt } = props;
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      icon="find-location"
      title={t("location-dialog-title")}
      description={t("location-dialog-description", { appName: appName(prompt.appId) })}
      choices={[
        { label: t("portal-deny"), pick: () => answer(false) },
        { label: t("portal-allow"), pick: () => answer(true) },
      ]}
      preferred={0}
    >
      <view class="flex-col gap-2">
        {prompt.reason ? <view class="text-sm text-muted">{prompt.reason}</view> : null}
        <view class="text-sm text-muted">{t("location-dialog-info")}</view>
      </view>
    </Dialog>
  );
}
