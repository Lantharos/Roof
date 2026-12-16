import { createSignal, onKey, tw, type Key } from "@lantharos/adler";

const shell = tw("grow flex items-center px-4 py-3 rounded-full bg-fill-13");
const caret = tw("w-px h-4 bg-ink");

export interface FieldProps {
  placeholder: string;
  secret?: boolean;
  submit(text: string): void;
  cancel(): void;
}

function typed(key: Key): string | null {
  return key.text && key.text >= " " && !key.ctrl && !key.alt && !key.logo ? key.text : null;
}

export function Field(props: FieldProps) {
  const [text, setText] = createSignal("");
  onKey((key) => {
    if (key.key === "Escape") return props.cancel();
    if (key.key === "Return" || key.key === "KP_Enter") {
      const value = text().trim();
      if (value) props.submit(value);
      return;
    }
    if (key.key === "BackSpace") return setText(text().slice(0, -1));
    const character = typed(key);
    if (character) setText(text() + character);
  });
  const shown = () => (props.secret ? "•".repeat(text().length) : text());
  return {
    text,
    node: (
      <view style={shell}>
        {() => (text() ? <view class="text-sm text-ink">{shown()}</view> : null)}
        <view style={caret} />
        {() => (text() ? null : <view class="text-sm text-ink-65 pl-px">{props.placeholder}</view>)}
      </view>
    ),
  };
}
