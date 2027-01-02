import { createSignal, symbol, tw } from "@lantharos/adler";
import { app, outputs, post, toplevels } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import { Scroller } from "../../../../../app/controls/scroller.tsx";
import { Dialog } from "../dialog.tsx";
import type { CapturePrompt } from "../feeds.ts";
import { captureChoices } from "./choices.tsx";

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
        label: output.main && outputs().length > 1 ? t("capture-main-display", { name: output.description || output.name }) : output.description || output.name,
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
  return name ? { subject: name, object: name } : { subject: t("capture-this-app-subject"), object: t("capture-this-app-object") };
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
  const choices = captureChoices(prompt, name.subject);
  const lists = prompt.displays || prompt.windows;
  const remote = prompt.purpose === "remote";
  const chooses = lists && !remote;
  const words = {
    screenshot: { icon: "camera-photo", title: t("capture-screenshot-title", { appName: name.object }), description: t("capture-screenshot-description", { appName: name.subject }), cancel: t("portal-cancel"), confirm: t("screenshot-take") },
    screencast: { icon: "screen-shared", title: t("screen-share-title", { appName: name.object }), description: t("screen-share-description", { appName: name.subject }), cancel: t("portal-cancel"), confirm: t("portal-share") },
    remote: {
      icon: "preferences-desktop-remote-desktop",
      title: t("screen-share-remote-desktop-title", { appName: name.object }),
      description: t(lists ? "screen-share-remote-desktop-with-screen" : "screen-share-remote-desktop-description", { appName: name.subject }),
      cancel: t("portal-deny"),
      confirm: t("portal-allow"),
    },
  }[prompt.purpose];
  const picked = () => chosen().map(({ kind, id, appId, title }) => ({ kind, id, appId, title }));
  return (
    <Dialog
      icon={words.icon}
      title={words.title}
      description={words.description}
      choices={[
        { label: words.cancel, pick: () => post("answer", { sources: [] }), suggested: !chooses },
        {
          label: words.confirm,
          enabled: () => (lists ? chosen().length > 0 : choices.devicesChosen()),
          pick: () => post("answer", { sources: picked(), confirmed: true, ...choices.answered() }),
          suggested: chooses,
        },
      ]}
    >
      <view class="flex-col gap-3">
        {lists && (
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
        )}
        {choices.view}
      </view>
    </Dialog>
  );
}
