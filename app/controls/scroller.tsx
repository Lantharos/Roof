import { createEffect, createSignal, tw, untrack, type AdlerNode, type Child } from "@lantharos/adler";

import { addViewport } from "../focus/focus.ts";

const viewport = tw("flex-col min-h-0 overflow-hidden");
const content = tw("flex-col shrink-0");

const EDGE = 26;

export function scrollFade(before: number, after: number, depth = EDGE): [number, number] {
  return [Math.max(0, Math.min(before, depth)), Math.max(0, Math.min(after, depth))];
}

export function revealOffset(offset: number, room: number, top: number, bottom: number, depth = EDGE) {
  const margin = Math.min(depth, Math.max(0, (room - (bottom - top)) / 2));
  if (top < offset + margin) return top - margin;
  if (bottom > offset + room - margin) return bottom + margin - room;
  return offset;
}

export interface Scroll {
  reveal(top: number, bottom: number): void;
}

export function Scroller(props: { children: Child; start?: number; scroll?: (scroll: Scroll) => void }) {
  const [room, setRoom] = createSignal(0);
  const [length, setLength] = createSignal(0);
  const [offset, setOffset] = createSignal(props.start ?? 0);
  const clamp = (value: number) => Math.min(Math.max(0, value), Math.max(0, length() - room()));
  createEffect(() => {
    if (room() === 0 || length() === 0) return;
    const clamped = clamp(untrack(offset));
    if (clamped !== untrack(offset)) setOffset(clamped);
  });
  props.scroll?.({
    reveal(top, bottom) {
      setOffset(clamp(revealOffset(offset(), room(), top, bottom)));
    },
  });
  const node = (
    <view placed style={() => ({ ...viewport, scrollFade: scrollFade(offset(), length() - room() - offset()) })} onLayout={(_, height) => setRoom(height)} onScroll={(delta) => setOffset(clamp(offset() + delta))}>
      <view style={() => ({ ...content, y: -offset() })} onLayout={(_, height) => setLength(height)}>
        {props.children}
      </view>
    </view>
  );
  addViewport(node as AdlerNode, (top, bottom) => setOffset(clamp(revealOffset(offset(), room(), top + offset(), bottom + offset()))));
  return node;
}
