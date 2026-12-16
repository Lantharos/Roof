import type { Child } from "@lantharos/adler";

export function Row(props: { description: string; children: Child }) {
  return (
    <view class="min-h-[33px] flex items-center gap-4">
      <view class="grow text-sm text-ink truncate">{props.description}</view>
      {props.children}
    </view>
  );
}
