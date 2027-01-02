import { open } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../app/i18n/index.ts";
import { Dialog } from "./dialog.tsx";
import type { HeadsetChoice, HeadsetPrompt } from "./feeds.ts";
import { Glyph, List, Row } from "./portal/rows.tsx";

const DEVICES: Record<HeadsetChoice, { title: () => string; icon: string }> = {
  headphones: { title: () => t("audio-device-headphones"), icon: "audio-headphones" },
  headset: { title: () => t("audio-device-headset"), icon: "audio-headset" },
  microphone: { title: () => t("audio-device-microphone"), icon: "audio-input-microphone" },
};

export function Headset(props: { prompt: HeadsetPrompt }) {
  const answer = (device: HeadsetChoice | null) => post("answer", { device });
  const openSettings = () => {
    open("luft-settings:sound");
    answer(null);
  };
  return (
    <Dialog
      icon="audio-headphones"
      title={t("audio-device-title")}
      choices={[
        { label: t("audio-device-cancel"), pick: () => answer(null) },
        { label: t("audio-device-sound-settings"), pick: openSettings },
      ]}
    >
      <List>
        {props.prompt.choices.map((device) => (
          <Row
            picture={<Glyph name={DEVICES[device].icon} />}
            title={DEVICES[device].title()}
            onClick={() => answer(device)}
          />
        ))}
      </List>
    </Dialog>
  );
}
