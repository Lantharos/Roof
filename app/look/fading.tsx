import { after, createEffect, createSignal, onCleanup, untrack, type Accessor, type Child, type PopupProps, type Style } from "@lantharos/adler";

const FADE_MS = 140;
const RISE = 8;

interface FadingProps extends Pick<PopupProps, "side" | "gap" | "onClose"> {
  open: Accessor<boolean>;
  look: Style;
  children: Child;
}

/** A small popup that fades in, and out again before it goes. */
export function FadingPopup(props: FadingProps) {
  const [present, setPresent] = createSignal(untrack(props.open));
  createEffect(() => {
    if (props.open()) setPresent(true);
    else if (untrack(present)) onCleanup(after(FADE_MS, () => setPresent(false)));
  });
  const style = (): Style => ({
    ...props.look,
    opacity: props.open() ? 1 : 0,
    y: props.open() ? 0 : RISE,
    starting: { opacity: 0, y: RISE },
    settle: "smooth",
    settleDuration: FADE_MS,
  });
  return () =>
    present() && (
      <popup side={props.side} grab={false} gap={props.gap} onClose={props.onClose}>
        <view style={style}>{props.children}</view>
      </popup>
    );
}
