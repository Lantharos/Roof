import { after, createSignal, onCleanup, tw, type PopupProps } from "@lantharos/adler";

import { FadingPopup } from "../look/fading.tsx";

const DELAY_MS = 550;

const look = tw("rounded-xl px-3 py-2 glass bg-glass-deep text-ink text-sm");

export function tooltip(label: () => string, side: PopupProps["side"] = "top") {
  const [shown, show] = createSignal(false);
  let cancel = () => {};
  const hide = () => {
    cancel();
    show(false);
  };
  onCleanup(() => cancel());
  return {
    hide,
    hover(inside: boolean) {
      hide();
      if (inside) cancel = after(DELAY_MS, () => show(true));
    },
    view: () => <FadingPopup open={shown} side={side} gap={8} look={look}>{label}</FadingPopup>,
  };
}
