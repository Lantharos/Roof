import { createSignal, tw, type AdlerNode, type Key, type Style } from "@lantharos/adler";

import { addStop, focusOn } from "../../../../../../app/focus/focus.ts";
import { textCursor } from "../../../../../../app/controls/text-input.tsx";
import { textLine } from "../../text/line.ts";
import { lineView } from "../../text/view.tsx";

const PADDING = 16;
const shell: Style = { ...tw("grow min-w-0 flex-col rounded-full bg-fill-13"), padding: [12, PADDING, 12, PADDING] };

export interface FieldProps {
  placeholder: string;
  submit(text: string): void;
  cancel(): void;
}

export function Field(props: FieldProps) {
  const [focused, light] = createSignal(false);
  const line = textLine();
  const { view, placing } = lineView({ line, fontSize: 14, focused, placeholder: () => props.placeholder });
  const type = (key: Key) => {
    if (["Tab", "ISO_Left_Tab", "Up", "Down"].includes(key.key)) return false;
    if (key.key === "Escape") props.cancel();
    else if (key.key === "Return" || key.key === "KP_Enter") {
      const value = line.text().trim();
      if (value) props.submit(value);
    } else line.key(key);
    return true;
  };
  const drag = placing(PADDING);
  const focus = () => focusOn(node);
  const node = (
    <view
      placed
      style={shell}
      onHover={textCursor()}
      onClick={focus}
      onDrag={{
        ...drag,
        start(...at) {
          focus();
          drag.start?.(...at);
        },
      }}
    >
      {view}
    </view>
  ) as AdlerNode;
  addStop(node, { light, type });
  focus();
  return { text: line.text, node };
}
