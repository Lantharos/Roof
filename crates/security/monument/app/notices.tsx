import { createMemo, feed, For, post, symbol, tw, type Accessor } from "@lantharos/adler";

import { palette } from "../../../../app/palette.ts";

interface Preview {
  title: string;
  body: string;
}

interface Source {
  app: string;
  title: string;
  icon: string | null;
  count: number;
  critical: boolean;
  previews: Preview[];
}

interface Player {
  title: string;
  artists: string;
  cover: string | null;
  playing: boolean;
  next: boolean;
  previous: boolean;
}

const SIDE_WIDTH = 340;
const SIDE_LIFT = 28;

const sources = feed<Source[]>("notices");
const player = feed<Player | null>("media");

const box = tw("flex gap-2.5 p-3 rounded-[20px] bg-fill-12 starting:opacity-0 starting:translate-y-3 ease-smooth");
const critical = tw("flex gap-2.5 p-3 rounded-[20px] bg-fill-12 border border-danger/40 starting:opacity-0 starting:translate-y-3 ease-smooth");
const control = tw("p-[9px] rounded-[10px] hover:bg-fill-10 active:bg-fill-24");
const idle = tw("p-[9px] rounded-[10px]");

function Icon(props: { src: () => string | null; top?: boolean }) {
  return (
    <view class={props.top ? "size-6 shrink-0 self-start" : "size-6 shrink-0"}>
      {() => <image class="size-6" src={props.src() ?? symbol("application-x-executable")} fit="contain" tint={props.src() ? undefined : palette["ink-85"]} />}
    </view>
  );
}

function Summary(props: { source: Accessor<Source> }) {
  return (
    <view style={() => (props.source().critical ? critical : box)}>
      <Icon src={() => props.source().icon} />
      <view class="grow flex items-center gap-2">
        <view class="grow text-[13px] font-medium text-ink-72 truncate">{() => props.source().title}</view>
        {() => props.source().count > 1 && <view class="px-2 rounded-full bg-fill-10 text-[13px] font-semibold text-ink">{props.source().count}</view>}
      </view>
    </view>
  );
}

function Details(props: { source: Accessor<Source> }) {
  return (
    <view style={() => (props.source().critical ? critical : box)}>
      <Icon src={() => props.source().icon} top />
      <view class="grow flex-col">
        <view class="text-[13px] font-medium text-ink-72 truncate">{() => props.source().title}</view>
        <For each={() => props.source().previews} by={(preview) => `${preview.title}\n${preview.body}`}>
          {(preview) => (
            <view class="flex-col gap-px pt-[3px]">
              <view class="text-sm font-semibold text-ink truncate">{() => preview().title}</view>
              {() => preview().body && <view class="text-[13px] text-ink-78 truncate">{preview().body}</view>}
            </view>
          )}
        </For>
      </view>
    </view>
  );
}

function Control(props: { icon: () => string; enabled: () => boolean; action: string }) {
  return (
    <view style={() => (props.enabled() ? control : idle)} onClick={() => props.enabled() && post("media", props.action)}>
      {() => <image class="size-4" src={symbol(props.icon())} fit="contain" tint={props.enabled() ? palette.ink : palette["ink-30"]} />}
    </view>
  );
}

function Media() {
  const present = createMemo(() => !!player());
  return () => {
    if (!present()) return null;
    let last = player()!;
    const live = () => (last = player() ?? last);
    return (
      <view style={box}>
        <view class="size-12 shrink-0 items-center justify-center rounded-[10px] bg-fill-10 overflow-hidden">
          {() => {
            const cover = live().cover;
            return cover ? <image class="size-12" src={cover} fit="cover" /> : <image class="size-[22px]" src={symbol("audio-x-generic")} fit="contain" tint={palette.ink} />;
          }}
        </view>
        <view class="grow flex-col justify-center">
          <view class="text-sm font-semibold text-ink truncate">{() => live().title}</view>
          <view class="text-xs text-ink-62 truncate">{() => live().artists}</view>
        </view>
        <Control icon={() => "media-skip-backward"} enabled={() => live().previous} action="previous" />
        <Control icon={() => (live().playing ? "media-playback-pause" : "media-playback-start")} enabled={() => true} action="toggle" />
        <Control icon={() => "media-skip-forward"} enabled={() => live().next} action="next" />
      </view>
    );
  };
}

export function Notices(props: { margin: () => number }) {
  return (
    <view style={() => ({ position: "absolute", inset: [null, props.margin(), props.margin() + SIDE_LIFT, null], width: SIDE_WIDTH, direction: "column", gap: 8 })}>
      <Media />
      <For each={() => sources() ?? []} by={(source) => `${source.app}:${source.previews.length > 0}`}>
        {(source) => (source().previews.length > 0 ? <Details source={source} /> : <Summary source={source} />)}
      </For>
    </view>
  );
}
