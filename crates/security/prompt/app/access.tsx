import { createSignal, symbol } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { Checkbox } from "../../../../app/controls/checkbox.tsx";
import { t } from "../../../../app/i18n/index.ts";
import { Dialog } from "./dialog.tsx";
import type { AccessPrompt } from "./feeds.ts";

function iconOf(asked: string): string {
  const name = asked.replace(/-symbolic$/, "");
  return name && symbol(name) ? name : "dialog-question";
}

export function Access(props: { prompt: AccessPrompt }) {
  const { prompt } = props;
  const [checked, setChecked] = createSignal(Object.fromEntries(prompt.choices.map((choice) => [choice.id, choice.checked])));
  const flip = (id: string) => setChecked({ ...checked(), [id]: !checked()[id] });
  const answer = (allow: boolean) => post("answer", { allow, choices: checked() });
  return (
    <Dialog
      icon={iconOf(prompt.icon)}
      title={prompt.title}
      description={prompt.subtitle}
      choices={[
        { label: prompt.deny || t("access-dialog-deny"), pick: () => answer(false) },
        { label: prompt.grant || t("access-dialog-allow"), pick: () => answer(true) },
      ]}
      options={
        prompt.choices.length > 0 && (
          <view class="flex-col">
            {prompt.choices.map((choice) => (
              <Checkbox label={choice.label} checked={() => checked()[choice.id]} toggle={() => flip(choice.id)} />
            ))}
          </view>
        )
      }
    >
      {prompt.body ? <view class="text-sm text-muted">{prompt.body}</view> : null}
    </Dialog>
  );
}
