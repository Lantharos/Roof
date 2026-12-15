import { app, createSignal, outputs, post, symbol, toplevels, tw } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";
import { Scroller } from "../../../app/scroller.tsx";
import { Dialog } from "./dialog.tsx";
import type { CapturePrompt } from "./feeds.ts";

interface Source {
  kind: "output" | "window";
  id: string;
  appId: string;
  title: string;
  label: string;
  icon: string;
  tinted: boolean;
}

const row = tw("h-11 shrink-0 flex items-center gap-3 px-3 rounded-xl hover:bg-hover active:bg-pressed");
const chosenRow = tw("h-11 shrink-0 flex items-center gap-3 px-3 rounded-xl bg-plate hover:bg-plate active:bg-pressed");

function sources(prompt: CapturePrompt): Source[] {
  const displays: Source[] = prompt.displays
    ? outputs().map((output) => ({
        kind: "output",
        id: output.name,
        appId: "",
        title: "",
        label: output.main && outputs().length > 1 ? `${output.description || output.name} (main)` : output.description || output.name,
        icon: symbol("video-display"),
        tinted: true,
      }))
    : [];
  const windows: Source[] = prompt.windows
    ? toplevels().map((window) => ({
        kind: "window",
        id: window.identifier,
        appId: window.appId,
        title: window.title,
        label: window.title || window.name,
        icon: window.icon || window.windowIcon || symbol("application-x-executable"),
        tinted: !(window.icon || window.windowIcon),
      }))
    : [];
  return [...displays, ...windows];
}

function named(appId: string): { subject: string; object: string } {
  const name = appId && app(appId).name;
  return name ? { subject: name, object: name } : { subject: "This app", object: "this app" };
}

export function Capture(props: { prompt: CapturePrompt }) {
  const { prompt } = props;
  const [chosen, setChosen] = createSignal<Source[]>([]);
  const isChosen = (source: Source) => chosen().some((picked) => picked.kind === source.kind && picked.id === source.id);
  const toggle = (source: Source) => {
    if (!prompt.multiple) return setChosen([source]);
    setChosen(isChosen(source) ? chosen().filter((picked) => !(picked.kind === source.kind && picked.id === source.id)) : [...chosen(), source]);
  };
  const name = named(prompt.appId);
  const words = {
    screenshot: { icon: "camera-photo", title: `Let ${name.object} take a screenshot?`, description: `${name.subject} will get a picture of what you choose.`, confirm: "Take screenshot" },
    screencast: { icon: "screen-shared", title: `Share your screen with ${name.object}?`, description: `${name.subject} will be able to see what you choose.`, confirm: "Share" },
    remote: { icon: "screen-shared", title: `Let ${name.object} control your computer?`, description: `${name.subject} will see what you choose and can use your mouse and keyboard.`, confirm: "Allow" },
  }[prompt.purpose];
  return (
    <Dialog
      icon={words.icon}
      title={words.title}
      description={words.description}
      choices={[
        { label: "Cancel", pick: () => post("answer", { sources: [] }) },
        {
          label: words.confirm,
          enabled: () => chosen().length > 0,
          pick: () => post("answer", { sources: chosen().map(({ kind, id, appId, title }) => ({ kind, id, appId, title })) }),
        },
      ]}
    >
      <view class="max-h-[308px] flex-col">
        <Scroller>
          <view class="flex-col gap-1">
            {() =>
              sources(prompt).map((source) => (
                <view style={() => (isChosen(source) ? chosenRow : row)} onClick={() => toggle(source)}>
                  <image class="size-6 shrink-0" src={source.icon} fit="contain" tint={source.tinted ? palette.ink : undefined} />
                  <view class="grow text-sm text-ink truncate">{source.label}</view>
                </view>
              ))
            }
          </view>
        </Scroller>
      </view>
    </Dialog>
  );
}
