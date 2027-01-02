import { createSignal } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";
import { pinDrop } from "../taskbar/dock/pins.ts";
import { leaveFocus } from "../taskbar/keyboard/focus.ts";
import { palette } from "../../../../../app/look/palette.ts";

export function TaskbarDrop(props: { radius: number }) {
  const [over, hover] = createSignal(false);
  return <view class="absolute inset-0" style={() => ({ radius: props.radius, background: over() ? palette["fill-20"] : undefined })}
    onClick={leaveFocus} onFiles={{ hover, drop: (uris) => { if (!pinDrop(uris)) post("send-drop", uris); } }} />;
}
