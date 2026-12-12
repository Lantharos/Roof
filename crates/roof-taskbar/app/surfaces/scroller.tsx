import { createEffect, createSignal, tw, untrack, type Child } from "@lantharos/adler";

const viewport = tw("flex-col min-h-0 overflow-hidden");
const content = tw("flex-col shrink-0");

export interface Scroll {
  reveal(top: number, bottom: number): void;
}

export function Scroller(props: { children: Child; scroll?: (scroll: Scroll) => void }) {
  const [room, setRoom] = createSignal(0);
  const [length, setLength] = createSignal(0);
  const [offset, setOffset] = createSignal(0);
  const clamp = (value: number) => Math.min(Math.max(0, value), Math.max(0, length() - room()));
  createEffect(() => {
    const clamped = clamp(untrack(offset));
    if (clamped !== untrack(offset)) setOffset(clamped);
  });
  props.scroll?.({
    reveal(top, bottom) {
      if (top < offset()) setOffset(clamp(top));
      else if (bottom > offset() + room()) setOffset(clamp(bottom - room()));
    },
  });
  return (
    <view style={viewport} onLayout={(_, height) => setRoom(height)} onScroll={(delta) => setOffset(clamp(offset() + delta))}>
      <view style={() => ({ ...content, y: -offset() })} onLayout={(_, height) => setLength(height)}>
        {props.children}
      </view>
    </view>
  );
}
