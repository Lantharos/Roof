import { onKey, tw, type Style } from "@lantharos/adler";

import { textCursor } from "../../../../../../app/text-input.tsx";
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
  const line = textLine();
  const { view, placing } = lineView({ line, fontSize: 14, focused: () => true, placeholder: () => props.placeholder });
  onKey((key) => {
    if (key.key === "Escape") props.cancel();
    else if (key.key === "Return" || key.key === "KP_Enter") {
      const value = line.text().trim();
      if (value) props.submit(value);
    } else line.key(key);
  });
  return {
    text: line.text,
    node: (
      <view style={shell} onHover={textCursor()} onDrag={placing(PADDING)}>
        {view}
      </view>
    ),
  };
}
