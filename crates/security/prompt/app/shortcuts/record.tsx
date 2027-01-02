import { createSignal, tw, type Key } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { RecordShortcutsPrompt } from "../feeds.ts";
import { named } from "../portal/rows.tsx";
import { canonical, claimable, fromKey, label, labels } from "./accelerators.ts";
import { Row } from "./row.tsx";

const keyButton = tw("h-[33px] shrink-0 px-3.5 items-center rounded-full bg-button hover:bg-button-hover active:bg-button-pressed");
const recordingButton = tw("h-[33px] shrink-0 px-3.5 items-center rounded-full bg-focus");

interface Recording {
  id: string;
  said?: string;
}

export function RecordShortcuts(props: { prompt: RecordShortcutsPrompt }) {
  const { prompt } = props;
  const unavailable = new Set(prompt.unavailable);
  const [edited, setEdited] = createSignal<Record<string, string[]>>({});
  const [recording, setRecording] = createSignal<Recording | null>(null);
  const current = (id: string) => edited()[id] ?? prompt.shortcuts.find((shortcut) => shortcut.id === id)!.accelerators;
  const choose = (id: string, accelerators: string[]) => {
    setEdited({ ...edited(), [id]: accelerators });
    setRecording(null);
  };
  const shown = (id: string) => {
    const now = recording();
    if (now?.id === id) return now.said ?? t("shortcuts-press-keys");
    return labels(current(id)) || t("shortcuts-not-set");
  };
  const taken = (id: string, accelerator: string) =>
    unavailable.has(canonical(accelerator)) ||
    prompt.shortcuts.some((shortcut) => shortcut.id !== id && current(shortcut.id).some((other) => canonical(other) === canonical(accelerator)));

  const record = (key: Key): boolean => {
    const now = recording();
    if (!now) return false;
    if (key.key === "Escape") setRecording(null);
    else if (key.key === "BackSpace") choose(now.id, []);
    else {
      const accelerator = fromKey(key);
      if (!accelerator) return true;
      if (!claimable(accelerator)) setRecording({ id: now.id, said: t("shortcuts-unusable", { shortcut: label(accelerator) }) });
      else if (taken(now.id, accelerator)) setRecording({ id: now.id, said: t("shortcuts-taken", { shortcut: label(accelerator) }) });
      else choose(now.id, [accelerator]);
    }
    return true;
  };

  const save = () => post("answer", { saved: true, shortcuts: Object.entries(edited()).map(([id, accelerators]) => ({ id, accelerators })) });
  return (
    <Dialog
      icon="preferences-desktop-keyboard-shortcuts"
      title={t("shortcuts-record-title", { appName: named(prompt.appId).object })}
      description={t("shortcuts-record-description")}
      size="roomy"
      choices={[
        { label: t("portal-cancel"), pick: () => post("answer", { saved: false }) },
        { label: t("shortcuts-save"), pick: save, suggested: true },
      ]}
      takesKey={record}
    >
      <view class="flex-col gap-1">
        {prompt.shortcuts.map((shortcut) => (
          <Row description={shortcut.description}>
            <view style={() => (recording()?.id === shortcut.id ? recordingButton : keyButton)} onClick={() => setRecording({ id: shortcut.id })}>
              <view class="text-[13px] font-medium text-ink">{() => shown(shortcut.id)}</view>
            </view>
          </Row>
        ))}
      </view>
    </Dialog>
  );
}
