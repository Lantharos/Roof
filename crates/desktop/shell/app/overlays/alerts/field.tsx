import { createSignal, tw, type Accessor, type Child, type Key } from "@lantharos/adler";
import { Caret, textCursor } from "../../../../../../app/text-input.tsx";

const box = tw("h-[39px] flex items-center px-4 rounded-full bg-field hover:bg-field-hover");
const selection = tw("rounded-sm bg-focus");

function typed(key: Key): string | null {
  return key.text && key.text >= " " && !key.ctrl && !key.alt && !key.logo ? key.text : null;
}

export interface AlertField {
  text: Accessor<string>;
  type(key: Key): boolean;
  node: () => Child;
}

export function alertField(initial: string, placeholder: string): AlertField {
  const [text, setText] = createSignal(initial);
  const [selected, setSelected] = createSignal(initial.length > 0);
  const replace = (value: string) => {
    setText(value);
    setSelected(false);
  };
  return {
    text,
    type(key) {
      if (key.key === "BackSpace") {
        replace(selected() ? "" : text().slice(0, -1));
        return true;
      }
      const character = typed(key);
      if (!character) return false;
      replace((selected() ? "" : text()) + character);
      return true;
    },
    node: () => (
      <view style={box} onHover={textCursor()} onClick={() => setSelected(false)}>
        {() => (text() ? <view style={selected() ? selection : {}}><view class="text-sm text-ink">{text()}</view></view> : null)}
        {() => (selected() ? null : <Caret watch={text} />)}
        {() => (text() ? null : <view class="text-sm text-ink-65 pl-px">{placeholder}</view>)}
      </view>
    ),
  };
}
