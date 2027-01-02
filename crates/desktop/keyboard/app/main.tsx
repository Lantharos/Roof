import { after, createEffect, createMemo, createSignal, render, untrack } from "@lantharos/adler";
import { hideLayer, showLayer } from "@lantharos/adler/shell";

import { followScheme } from "../../../../app/look/scheme.ts";
import { Emoji } from "./emoji.tsx";
import { desktop, field, touchTyping } from "./feeds.ts";
import { height, MARGIN, PADDING } from "./geometry.ts";
import { Keyboard } from "./keyboard.tsx";
import { followLayout } from "./layout.ts";
import { clearModifiers } from "./typing.ts";

const SLIDE_MS = 220;

followScheme(desktop);
followLayout();

const [dismissed, setDismissed] = createSignal(false);
const [emojiOpen, setEmojiOpen] = createSignal(false);
const [shown, setShown] = createSignal(false);
let stopHiding: (() => void) | null = null;

const active = createMemo(() => field()?.active && !field()?.hidden);

const wanted = createMemo(() => active() && !dismissed() && (!!touchTyping() || !!desktop()?.screenKeyboard));

const activations = createMemo(() => field()?.activations ?? 0);

createEffect(() => {
  activations();
  untrack(() => setDismissed(false));
});

createEffect(() => {
  const want = wanted();
  const room = height() + MARGIN;
  untrack(() => {
    stopHiding?.();
    stopHiding = null;
    if (want) {
      showLayer(0, room, room);
      setShown(true);
      return;
    }
    if (!shown()) {
      hideLayer();
      return;
    }
    setShown(false);
    setEmojiOpen(false);
    clearModifiers();
    stopHiding = after(SLIDE_MS, hideLayer);
  });
});

const panel = () => ({
  width: "100%" as const,
  height: height(),
  padding: [PADDING, PADDING, PADDING, PADDING] as [number, number, number, number],
  radius: 22,
  glass: true,
  y: shown() ? 0 : height() + MARGIN,
  opacity: shown() ? 1 : 0,
  settle: shown() ? ("arrive" as const) : ("snappy" as const),
  starting: { y: height() + MARGIN, opacity: 0 },
});

render(() => (
  <view class="w-full h-full flex-col justify-end px-2 pb-2">
    <view class="flex-col bg-glass-deep" style={panel}>
      {() =>
        emojiOpen() ? (
          <Emoji close={() => setEmojiOpen(false)} />
        ) : (
          <Keyboard hide={() => setDismissed(true)} openEmoji={() => setEmojiOpen(true)} />
        )
      }
    </view>
  </view>
));
