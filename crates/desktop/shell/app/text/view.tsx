import { createMemo, createSignal, measureText, type Child, type Drag } from "@lantharos/adler";

import { palette } from "../../../../../app/look/palette.ts";
import { Caret } from "../../../../../app/controls/text-input.tsx";
import type { TextLine } from "./line.ts";

interface LineViewOptions {
  line: TextLine;
  fontSize: number;
  fontWeight?: number;
  focused: () => boolean;
  placeholder?: () => string | undefined;
  maxWidth?: number;
}

export function lineView({ line, focused, placeholder, maxWidth, ...font }: LineViewOptions) {
  const { text, caret, anchor } = line;
  const [measured, setMeasured] = createSignal(0);
  const width = () => maxWidth ?? measured();
  const height = Math.ceil(font.fontSize * 1.4);
  const position = (at: number) => measureText([...text()].slice(0, at).join(""), font).width;
  const x = createMemo(() => position(caret()));
  const offset = () => (width() ? Math.max(0, x() + 2 - width()) : 0);

  function indexAt(target: number) {
    let low = 0;
    let high = [...text()].length;
    while (low < high) {
      const middle = (low + high) >> 1;
      if (target < (position(middle) + position(middle + 1)) / 2) high = middle;
      else low = middle + 1;
    }
    return low;
  }

  const placing = (inset: number): Drag => {
    let start = 0;
    return {
      start(pressed) {
        start = pressed - inset + offset();
        const at = indexAt(start);
        line.select(at, at);
      },
      move: (dx) => line.select(anchor(), indexAt(start + dx)),
    };
  };

  const view: Child = (
    <view class="relative overflow-hidden items-center" style={{ height, maxWidth, padding: [0, 2, 0, 0] }} onLayout={setMeasured}>
      {() => {
        if (!focused() || !line.selecting()) return;
        const from = position(anchor());
        return <view class="absolute rounded-sm bg-fill-20" style={{
          height, inset: [0, null, null, Math.min(from, x()) - offset()], width: Math.abs(from - x()),
        }} />;
      }}
      <view style={() => ({ ...font, shrink: 0, color: text() ? palette.ink : palette.quiet, x: text() ? -offset() : 3 })}>
        {() => text() || placeholder?.()}
      </view>
      {() => focused() && !line.selecting() && <Caret watch={caret} height={height - 4} left={() => x() - offset()} />}
    </view>
  );
  return { view, placing };
}
