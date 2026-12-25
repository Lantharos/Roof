import { app, createEffect, createMemo, displaysOn, feed, forgetImage, launch, onCleanup, post, symbol, tw } from "@lantharos/adler";

import { palette } from "../../../../../app/palette.ts";
import { controls } from "../extensions/catalog.ts";
import { locked } from "../feeds.ts";
import { Glyph } from "../glyph.tsx";
import { center } from "./frame/status.ts";

interface Player {
  bus: string;
  title: string;
  artists: string;
  cover: string | null;
  app: string;
  identity: string;
  raisable: boolean;
  playing: boolean;
  next: boolean;
  previous: boolean;
}

const player = feed<Player | null>("media");
const card = tw("flex items-center gap-0.5 p-2 rounded-2xl bg-fill-7 lens");
const open = tw("grow flex items-center gap-3 rounded-[10px] active:squeeze");
const cover = tw("size-12 shrink-0 flex items-center justify-center rounded-[10px] bg-fill-10 overflow-hidden");
const controlButton = tw("p-[9px] rounded-[10px] hover:bg-fill-10 active:bg-fill-24");
const disabledButton = tw("p-[9px] rounded-[10px]");

const artworkShown = createMemo(() =>
  displaysOn() && (center.shown() || locked() === true || !!controls()?.some((item) => item.kind === "media")),
);
createEffect(() => post("artwork", artworkShown()));

function command(current: Player, action: string) {
  post("media", { bus: current.bus, action });
}

function raise(current: Player) {
  if (current.raisable) command(current, "raise");
  else if (current.app && app(current.app).launchable) launch(current.app);
}

function Cover(props: { player: () => Player }) {
  const art = createMemo(() => props.player().cover);
  let previous: string | null = null;
  createEffect(() => {
    const next = art();
    if (previous && previous !== next) forgetImage(previous);
    previous = next;
  });
  onCleanup(() => {
    if (previous) forgetImage(previous);
  });
  return (
    <view style={cover}>
      {() => {
        const current = props.player();
        if (current.cover) return <image class="size-12" src={current.cover} fit="cover" />;
        const known = current.app ? app(current.app) : null;
        if (known?.launchable && known.icon) return <image class="size-8" src={known.icon} fit="contain" />;
        return <image style={{ width: 22, height: 22 }} src={symbol("audio-x-generic")} fit="contain" tint={palette.ink} />;
      }}
    </view>
  );
}

function Control(props: { icon: () => string; enabled: () => boolean; run: () => void }) {
  return (
    <view style={() => (props.enabled() ? controlButton : disabledButton)} onClick={() => props.enabled() && props.run()}>
      {() => <Glyph name={props.icon()} tint={props.enabled() ? palette.ink : palette["ink-30"]} />}
    </view>
  );
}

export function Media() {
  const present = createMemo(() => !!player());
  return () => {
    if (!present()) return null;
    let last = player()!;
    const live = () => (last = player() ?? last);
    return (
      <view style={card}>
        <view style={open} onClick={() => raise(live())}>
          <Cover player={live} />
          <view class="grow flex-col justify-center">
            <view class="text-sm font-semibold text-ink truncate">{() => live().title}</view>
            <view class="text-xs text-ink-62 truncate">{() => live().artists}</view>
          </view>
        </view>
        <Control icon={() => "media-skip-backward"} enabled={() => live().previous} run={() => command(live(), "previous")} />
        <Control icon={() => (live().playing ? "media-playback-pause" : "media-playback-start")} enabled={() => true} run={() => command(live(), "toggle")} />
        <Control icon={() => "media-skip-forward"} enabled={() => live().next} run={() => command(live(), "next")} />
      </view>
    );
  };
}
