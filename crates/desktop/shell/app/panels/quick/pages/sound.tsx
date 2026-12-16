import { For } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { MenuItem, MenuNote, MenuSeparator, ToggleMenu } from "../menu.tsx";
import { act, audio, openSettings, type Sink } from "../state.ts";

function deviceIcon(sink: Sink, input: boolean): string {
  if (input) return "audio-input-microphone";
  return /headphone|headset/i.test(sink.description) ? "audio-headphones" : "audio-speakers";
}

export function SoundMenu(props: { input: boolean }) {
  const devices = () => (props.input ? audio()?.inputs : audio()?.outputs) ?? [];
  const chosen = () => (props.input ? audio()?.input : audio()?.output);
  return (
    <ToggleMenu icon={props.input ? "audio-input-microphone" : "audio-headphones"} title={props.input ? t("volume-input-title") : t("volume-output-title")} on={() => true}>
      {() => devices().length === 0 && <MenuNote text={() => t("quick-settings-no-devices")} />}
      <For each={devices} by={(sink) => sink.name}>
        {(sink) => (
          <MenuItem
            icon={() => deviceIcon(sink(), props.input)}
            label={() => sink().description}
            checked={() => chosen() === sink().name}
            run={() => act("default", { input: props.input, name: sink().name })}
          />
        )}
      </For>
      <MenuSeparator />
      <MenuItem label={() => t("volume-sound-settings")} run={() => openSettings("sound")} />
    </ToggleMenu>
  );
}
