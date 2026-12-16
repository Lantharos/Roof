import { post, symbol } from "@lantharos/adler";

import { t } from "../../../../app/i18n/index.ts";
import { Dialog } from "./dialog.tsx";
import type { AccessPrompt } from "./feeds.ts";

function iconOf(asked: string): string {
  const name = asked.replace(/-symbolic$/, "");
  return name && symbol(name) ? name : "dialog-question";
}

export function Access(props: { prompt: AccessPrompt }) {
  const { prompt } = props;
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      icon={iconOf(prompt.icon)}
      title={prompt.title}
      description={prompt.subtitle}
      choices={[
        { label: prompt.deny || t("access-dialog-deny"), pick: () => answer(false) },
        { label: prompt.grant || t("access-dialog-allow"), pick: () => answer(true) },
      ]}
    >
      {prompt.body && <view class="text-sm text-muted">{prompt.body}</view>}
    </Dialog>
  );
}
