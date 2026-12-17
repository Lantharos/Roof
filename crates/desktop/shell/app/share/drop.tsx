import { createSignal, post } from "@lantharos/adler";
import { palette } from "../../../../../app/palette.ts";

export function TaskbarDrop(props: { radius: number }) {
  const [over, hover] = createSignal(false);
  return <view class="absolute inset-0" style={() => ({ radius: props.radius, background: over() ? palette["fill-20"] : undefined })}
    onFiles={{ hover, drop: (uris) => post("send-drop", uris) }} />;
}
