import { symbol } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import { Dialog } from "../dialog.tsx";
import { account, type AccountPrompt } from "../feeds.ts";
import { named, Row } from "./rows.tsx";

function Avatar() {
  return (
    <view class="size-10 shrink-0 items-center justify-center">
      {() => {
        const icon = account()?.icon;
        return icon ? (
          <image class="size-10 rounded-full" src={icon} fit="cover" />
        ) : (
          <view class="size-10 items-center justify-center rounded-full bg-fill-12">
            <image class="size-6" src={symbol("avatar-default")} fit="contain" tint={palette["ink-94"]} />
          </view>
        );
      }}
    </view>
  );
}

export function Account(props: { prompt: AccountPrompt }) {
  const { prompt } = props;
  const answer = (confirmed: boolean) => post("answer", { confirmed });
  return (
    <Dialog
      icon="avatar-default"
      title={t("portal-account-title", { appName: named(prompt.appId).object })}
      description={prompt.reason}
      choices={[
        { label: t("portal-deny"), pick: () => answer(false) },
        { label: t("portal-allow"), pick: () => answer(true) },
      ]}
    >
      {() => {
        const person = account();
        return person && <Row picture={<Avatar />} title={person.name} subtitle={person.user} />;
      }}
    </Dialog>
  );
}
