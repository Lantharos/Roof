import { controls } from "../../extensions/catalog.ts";
import { createEffect, createMemo, createSignal, For, tw } from "@lantharos/adler";
import { app, post } from "@lantharos/adler/shell";

import { Stop } from "../../../../../../app/focus/stop.tsx";
import { formats, t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { privacy as services, type PrivacyEntry, type PrivacyUse } from "../../feeds.ts";
import { Glyph } from "../../glyph.tsx";
import { stopListening } from "../../overlays/osd/dictation/session.ts";
import { PanelFrame, PanelPopup } from "../frame/frame.tsx";
import type { PanelPlace } from "../frame/placement.ts";
import { createPanel } from "../frame/panel.ts";

const frame = tw("w-[340px] flex-col gap-0.5 p-2 rounded-3xl glass bg-glass border border-ink/10");
const row = tw("flex items-center gap-3 p-2");
const picture = tw("size-9 shrink-0 flex items-center justify-center rounded-[10px] bg-fill-10");
const stopButton = tw("shrink-0 px-3.5 py-2 rounded-full bg-button hover:bg-button-hover active:bg-button-pressed active:squeeze");
const stoppingButton = tw("shrink-0 px-3.5 py-2 rounded-full bg-button-pressed");

const SYMBOLS: Record<PrivacyUse, string> = {
  camera: "camera-web",
  microphone: "audio-input-microphone",
  screen: "screen-shared",
  control: "preferences-desktop-remote-desktop",
  windows: "media-record",
  tandem: "input-mouse",
  typing: "input-keyboard",
};

const LABELS: Record<PrivacyUse, string> = {
  camera: "privacy-camera",
  microphone: "privacy-microphone",
  screen: "privacy-screen",
  control: "privacy-control",
  windows: "privacy-windows",
  tandem: "privacy-tandem",
  typing: "privacy-typing",
};

export const usesText = (uses: PrivacyUse[]) => [...new Set(uses)].map((use) => t(LABELS[use])).join(", ");

export const privacy = createPanel();

export const entries = createMemo<PrivacyEntry[]>(() => [
  ...services() ?? [],
  ...(controls() ?? []).filter(item => item.kind === "typing").map((item): PrivacyEntry => ({
    extensionControl: item.control, app: "", name: item.name, verified: true, dictation: false, uses: ["typing"], stops: [],
  })),
]);

const [stopping, setStopping] = createSignal<ReadonlySet<string>>(new Set());
const keyOf = (entry: PrivacyEntry) => (entry.dictation ? "dictation" : `${entry.verified}:${entry.app}:${entry.name}`);

createEffect(() => {
  const shown = new Set((entries() ?? []).map(keyOf));
  setStopping((current) => new Set([...current].filter((key) => shown.has(key))));
  if (shown.size === 0) privacy.close();
});

function stop(entry: PrivacyEntry) {
  if (entry.extensionControl) {
    privacy.close();
    post("extensions", { control: entry.extensionControl, action: "settings" });
    return;
  }
  setStopping((current) => new Set([...current, keyOf(entry)]));
  if (entry.dictation) stopListening();
  else post("privacy", { stop: entry.stops });
}

function name(entry: PrivacyEntry): string {
  if (entry.dictation) return t("privacy-dictation");
  if (entry.app.startsWith("/")) return entry.app.split("/").at(-1)!;
  if (entry.app) {
    const known = app(entry.app);
    return known.file ? known.name : entry.app;
  }
  if (!entry.name) return t("privacy-unknown-app");
  return entry.verified ? entry.name : t("privacy-reported-app", { name: entry.name });
}

function Picture(props: { entry: () => PrivacyEntry }) {
  return (
    <view style={picture}>
      {() => {
        const entry = props.entry();
        const icon = entry.app && !entry.dictation ? app(entry.app).icon : null;
        if (icon) return <image class="size-9" src={icon} fit="contain" />;
        return <Glyph name={SYMBOLS[entry.uses[0]]} size={18} tint={palette.ink} />;
      }}
    </view>
  );
}

function Row(props: { entry: () => PrivacyEntry }) {
  const uses = () => new Intl.ListFormat(formats(), { type: "unit", style: "short" }).format(props.entry().uses.map((used) => t(LABELS[used])));
  const busy = () => stopping().has(keyOf(props.entry()));
  return (
    <view style={row}>
      <Picture entry={props.entry} />
      <view class="grow flex-col justify-center min-w-0">
        <view class="text-sm font-semibold text-ink truncate">{() => name(props.entry())}</view>
        <view class="text-xs text-ink-62 truncate">{uses}</view>
      </view>
      <Stop style={() => (busy() ? stoppingButton : stopButton)} press={() => busy() || stop(props.entry())}>
        <view class="text-xs text-ink">{() => props.entry().extensionControl ? t("privacy-typing-settings") : t("privacy-stop")}</view>
      </Stop>
    </view>
  );
}

export function PrivacyPanel(props: { place: PanelPlace }) {
  return (
    <PanelPopup panel={privacy} place={props.place}>
      <PanelFrame style={frame}>
        <For each={() => entries() ?? []} by={keyOf}>
          {(entry) => <Row entry={entry} />}
        </For>
      </PanelFrame>
    </PanelPopup>
  );
}
