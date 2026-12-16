import { post, spawn } from "@lantharos/adler";

import { Dialog } from "./dialog.tsx";
import type { HeadsetChoice, HeadsetPrompt } from "./feeds.ts";
import { Glyph, List, Row } from "./portal/rows.tsx";

const DEVICES: Record<HeadsetChoice, { title: string; icon: string }> = {
  headphones: { title: "Headphones", icon: "audio-headphones" },
  headset: { title: "Headset", icon: "audio-headset" },
  microphone: { title: "Microphone", icon: "audio-input-microphone" },
};

export function Headset(props: { prompt: HeadsetPrompt }) {
  const answer = (device: HeadsetChoice | null) => post("answer", { device });
  const openSettings = () => {
    spawn("xdg-open", "kestrel-settings:sound");
    answer(null);
  };
  return (
    <Dialog
      icon="audio-headphones"
      title="What did you plug in?"
      choices={[
        { label: "Cancel", pick: () => answer(null) },
        { label: "Sound settings", pick: openSettings },
      ]}
    >
      <List>
        {props.prompt.choices.map((device) => (
          <Row
            picture={<Glyph name={DEVICES[device].icon} />}
            title={DEVICES[device].title}
            onClick={() => answer(device)}
          />
        ))}
      </List>
    </Dialog>
  );
}
