import { tw } from "@lantharos/adler";

import { SoundMenu } from "./pages/sound.tsx";
import { Slider } from "./slider.tsx";
import { act, audio, type Sink } from "./state.ts";

const inline = tw("w-full mt-0.5 mb-1");

function current(input: boolean): Sink | undefined {
  const state = audio();
  if (!state) return undefined;
  const name = input ? state.input : state.output;
  return (input ? state.inputs : state.outputs).find((sink) => sink.name === name);
}

function volumeIcon(sink: Sink | undefined, input: boolean): string {
  const percent = sink?.percent ?? 0;
  if (input) return !sink || sink.muted || percent === 0 ? "microphone-sensitivity-muted" : "audio-input-microphone";
  if (!sink || sink.muted || percent === 0) return "audio-volume-muted";
  return percent < 34 ? "audio-volume-low" : percent < 67 ? "audio-volume-medium" : "audio-volume-high";
}

export function VolumeSlider(props: { input: boolean; open: () => boolean; toggle: () => void }) {
  const sink = () => current(props.input);
  const hasMenu = () => ((props.input ? audio()?.inputs : audio()?.outputs) ?? []).length > 1;
  return (
    <view class="flex-col">
      {() => (
        <Slider
          icon={() => volumeIcon(sink(), props.input)}
          value={() => (sink()?.muted ? 0 : (sink()?.percent ?? 0) / 100)}
          set={(value) => {
            const name = sink()?.name;
            if (!name) return;
            if (sink()?.muted) act("mute", { input: props.input, name, on: false });
            act("volume", { input: props.input, name, percent: value * 100 });
          }}
          toggle={() => {
            const target = sink();
            if (target) act("mute", { input: props.input, name: target.name, on: !target.muted });
          }}
          menu={hasMenu() ? { open: props.open, toggle: props.toggle } : undefined}
        />
      )}
      {() =>
        props.open() && (
          <view style={inline}>
            <SoundMenu input={props.input} />
          </view>
        )
      }
    </view>
  );
}
