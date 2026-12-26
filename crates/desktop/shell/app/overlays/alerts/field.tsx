import { tw, type Child, type Key } from "@lantharos/adler";

import { textCursor } from "../../../../../../app/controls/text-input.tsx";
import { textLine, type TextLine } from "../../text/line.ts";
import { lineView } from "../../text/view.tsx";

const PADDING = 16;
const box = tw("h-[39px] flex-col justify-center rounded-full bg-field hover:bg-field-hover");

export interface AlertField {
  text: TextLine["text"];
  type: (key: Key) => void;
  node: (focused: () => boolean, focus: () => void) => Child;
}

export function alertField(initial: string, placeholder: string): AlertField {
  const line = textLine();
  line.set(initial, true);
  return {
    text: line.text,
    type: line.key,
    node(focused, focus) {
      const { view, placing } = lineView({ line, fontSize: 14, focused, placeholder: () => placeholder });
      const drag = placing(PADDING);
      return (
        <view
          style={{ ...box, padding: [0, PADDING, 0, PADDING] }}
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
      );
    },
  };
}
