import { post, symbol } from "@lantharos/adler";

import { palette } from "../../../../app/palette.ts";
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
      title={`Let ${named(prompt.appId).object} see your name and picture?`}
      description={prompt.reason}
      choices={[
        { label: "Don’t allow", pick: () => answer(false) },
        { label: "Allow", pick: () => answer(true) },
      ]}
    >
      {() => {
        const person = account();
        return person && <Row picture={<Avatar />} title={person.name} subtitle={person.user} />;
      }}
    </Dialog>
  );
}
