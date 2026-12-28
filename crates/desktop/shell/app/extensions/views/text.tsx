import { after, createEffect, createMemo, createSignal, measureText, onCleanup, type Style } from "@lantharos/adler";
import { palette } from "../../../../../../app/look/palette.ts";
import type { Node } from "../state.ts";

export function Text(props: { node: () => Node; taskbar: boolean }) {
  const { node } = props;
  const [hovered, hover] = createSignal(false);
  const [slide, setSlide] = createSignal(false);
  const style = (): Style => {
    const title = node().style === "title";
    const number = node().style === "number";
    const caption = node().style === "caption";
    const fontSize = caption ? 12 : props.taskbar ? 13 : title ? 15 : number ? 22 : 13;
    return { fontSize, fontWeight: title || number ? 600 : 400, tabular: number || caption, color: caption ? palette.quiet : palette.ink };
  };
  const text = createMemo(() => node().text ?? "");
  const overflow = createMemo(() => {
    const width = node().maxWidth;
    return node().marquee && width ? Math.max(0, Math.ceil(measureText(text(), style()).width) - width) : 0;
  });
  createEffect(() => {
    const extra = overflow();
    if (!extra) return;
    const time = Math.round(extra * 24);
    text();
    hovered();
    setSlide(false);
    onCleanup(after(900, () => setSlide(true)));
    onCleanup(after(1800 + time, () => setSlide(false)));
  });
  const sliding = createMemo(() => overflow() > 0);
  return () => sliding()
    ? <view class="overflow-hidden" style={() => ({ width: node().maxWidth })} onHover={hover}>
        <view style={() => ({
          ...style(), shrink: 0, width: node().maxWidth! + overflow(),
          x: slide() ? -overflow() : 0, settle: "smooth", settleDuration: slide() ? Math.round(overflow() * 24) : 300,
        })}>{text}</view>
      </view>
    : <view class="truncate" style={() => ({ ...style(), maxWidth: node().maxWidth })}>{text}</view>;
}
