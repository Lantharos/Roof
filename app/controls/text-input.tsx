import { createEffect, createSignal, cursor, every, motion, onCleanup, type Accessor, type Style } from "@lantharos/adler";

import { palette } from "../look/palette.ts";

export function textCursor() {
  let inside = false;
  onCleanup(() => {
    if (inside) cursor("default");
  });
  return (entered: boolean) => {
    inside = entered;
    cursor(entered ? "text" : "default");
  };
}

export function Caret(props: { watch: Accessor<unknown>; height?: number; left?: Accessor<number> }) {
  const [visible, show] = createSignal(true);
  createEffect(() => {
    props.watch();
    show(true);
    if (motion() === "full") onCleanup(every(530, () => show(!visible())));
  });
  const style = (): Style => ({
    width: 1.5, height: props.height ?? 16, shrink: 0, background: palette.ink,
    opacity: visible() ? 1 : 0, settle: "follow",
    ...(props.left && { position: "absolute", inset: [2, null, null, props.left()] }),
  });
  return <view style={style} />;
}
