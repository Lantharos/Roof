import { createSignal, post } from "@lantharos/adler";

import { Checkbox } from "../../../app/checkbox.tsx";
import { Scroller } from "../../../app/scroller.tsx";
import { Dialog } from "./dialog.tsx";
import type { CrashPrompt } from "./feeds.ts";

function Contents(props: { body: string; close: () => void }) {
  return (
    <Dialog
      title="What the report says"
      description="This is exactly what would be sent."
      size="report"
      choices={[{ label: "Close", pick: props.close, suggested: true }]}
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
            description="A report can help fix this. It never includes your files, what was on the screen, or anything that says who you are."
            size="roomy"
            choices={[
              { label: "What’s in it", pick: () => setReading(true) },
              { label: "Don’t send", pick: () => answer(false) },
              { label: "Send", pick: () => answer(true), suggested: true },
            ]}
            dismiss={() => answer(false, false)}
            options={<Checkbox label="Do the same next time without asking" checked={remember} toggle={() => setRemember(!remember())} />}
          />
        )
      }
    </view>
  );
}
