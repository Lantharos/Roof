import { after, createSignal, onCleanup, type PopupProps } from "@lantharos/adler";

const DELAY_MS = 550;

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
    view: () => shown() && <popup side={side} grab={false} gap={8} class="rounded-xl px-3 py-2 glass bg-glass-deep text-ink text-sm">{label}</popup>,
  };
}
