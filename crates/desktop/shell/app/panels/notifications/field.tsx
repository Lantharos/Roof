import { createSignal, tw, type AdlerNode, type Key } from "@lantharos/adler";

import { addStop, focusOn } from "../../../../../../app/focus/focus.ts";
import { Caret, textCursor } from "../../../../../../app/text-input.tsx";
import { clipboardText } from "../../pickers/index.ts";

const shell = tw("grow flex items-center px-4 py-3 rounded-full bg-fill-13");

export interface FieldProps {
  placeholder: string;
  submit(text: string): void;
  cancel(): void;
}

export function Field(props: FieldProps) {
  const [text, setText] = createSignal("");
  const [focused, light] = createSignal(false);
  const type = (key: Key) => {
    if (["Tab", "ISO_Left_Tab", "Up", "Down"].includes(key.key)) return false;
    if (key.key === "Escape") props.cancel();
    else if (key.key === "Return" || key.key === "KP_Enter") {
      const value = text().trim();
      if (value) props.submit(value);
    } else if (key.key === "BackSpace") setText([...text()].slice(0, -1).join(""));
    else if (key.ctrl && key.key === "v") setText(text() + (clipboardText() ?? "").replace(/\s+/g, " "));
    else if (key.text && key.text >= " " && !key.ctrl && !key.alt && !key.logo) setText(text() + key.text);
    return true;
  };
  const node = (
    <view placed style={shell} onHover={textCursor()} onClick={() => focusOn(node)}>
      {() => (text() ? <view class="text-sm text-ink">{text()}</view> : null)}
      {() => focused() && <Caret watch={text} />}
      {() => (text() ? null : <view class="text-sm text-ink-65 pl-px">{props.placeholder}</view>)}
    </view>
  ) as AdlerNode;
  addStop(node, { light, type });
  focusOn(node);
  return { text, node };
}
