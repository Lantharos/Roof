import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { BindShortcutsPrompt } from "../feeds.ts";
import { named } from "../portal/rows.tsx";
import { Row } from "./row.tsx";

export function AllowShortcuts(props: { prompt: BindShortcutsPrompt }) {
  const { prompt } = props;
  const name = named(prompt.appId).object;
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      icon="preferences-desktop-keyboard-shortcuts"
      title={t("shortcuts-consent-title", { appName: name })}
      description={t("shortcuts-consent-description", { appName: name })}
      size="roomy"
      choices={[
        { label: t("portal-deny"), pick: () => answer(false), suggested: true },
        { label: t("portal-allow"), pick: () => answer(true) },
      ]}
    >
      <view class="flex-col gap-1">
        {prompt.shortcuts.map((shortcut) => (
          <Row description={shortcut.description}>
            <view class="h-[33px] shrink-0 px-3.5 items-center rounded-full bg-button">
              <view class="text-[13px] font-medium text-ink">{shortcut.keys}</view>
            </view>
          </Row>
        ))}
      </view>
    </Dialog>
  );
}
