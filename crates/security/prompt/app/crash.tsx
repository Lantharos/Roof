import { createSignal } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { Checkbox } from "../../../../app/controls/checkbox.tsx";
import { t } from "../../../../app/i18n/index.ts";
import { Scroller } from "../../../../app/controls/scroller.tsx";
import { Dialog } from "./dialog.tsx";
import type { CrashPrompt } from "./feeds.ts";

function Contents(props: { body: string; close: () => void }) {
  return (
    <Dialog
      title={t("crash-reports-contents-title")}
      description={t("crash-reports-contents-body")}
      size="report"
      choices={[{ label: t("crash-reports-close"), pick: props.close, suggested: true }]}
    >
      <view class="max-h-[352px] flex-col px-3 py-2.5 rounded-[10px] bg-fill-5">
        <Scroller>
          <view class="font-mono text-xs text-ink-85">{props.body}</view>
        </Scroller>
      </view>
    </Dialog>
  );
}

export function Crash(props: { prompt: CrashPrompt }) {
  const { prompt } = props;
  const [remember, setRemember] = createSignal(false);
  const [reading, setReading] = createSignal(false);
  const answer = (send: boolean, remembered = remember()) => post("answer", { send, remember: remembered });
  return (
    <view>
      {() =>
        reading() ? (
          <Contents body={prompt.body} close={() => setReading(false)} />
        ) : (
          <Dialog
            icon="dialog-warning"
            title={prompt.title}
            description={t("crash-reports-body")}
            size="roomy"
            choices={[
              { label: t("crash-reports-contents"), pick: () => setReading(true) },
              { label: t("crash-reports-dont-send"), pick: () => answer(false) },
              { label: t("crash-reports-send"), pick: () => answer(true), suggested: true },
            ]}
            dismiss={() => answer(false, false)}
            options={<Checkbox label={t("crash-reports-remember")} checked={remember} toggle={() => setRemember(!remember())} />}
          />
        )
      }
    </view>
  );
}
