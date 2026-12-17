import { after, createEffect, createMemo, createSignal, measureText, onCleanup, type Key, type Style } from "@lantharos/adler";
import { palette } from "../../../../../../app/palette.ts";
import { act, type Node } from "../state.ts";

export function Text(props: { node: () => Node; taskbar: boolean }) {
  const { node } = props;
  const [hovered, hover] = createSignal(false);
  const [slide, setSlide] = createSignal(false);
  const style = (): Style => {
    const title = node().style === "title";
    const number = node().style === "number";
    const caption = node().style === "caption";
    const fontSize = caption ? 12 : props.taskbar ? 13 : title ? 15 : number ? 22 : 13;
    return { fontSize, fontWeight: title || number ? 600 : 400, tabular: number, color: caption ? palette.quiet : palette.ink };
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

type Field = { focus(): void; key(event: Key): void };
export function editor() {
  const fields = new Set<Field>();
  const [focused, set] = createSignal<Field | undefined>(undefined);
  return {
    add(field: Field) {
      fields.add(field);
      if (fields.size === 1) set(field);
      onCleanup(() => {
        fields.delete(field);
        if (focused() === field) set([...fields][0]);
      });
    },
    focused, set,
    key(event: Key) {
      if (!fields.size) return;
      if (event.key === "Tab") {
        const order = [...fields];
        order[(order.indexOf(focused()!) + (event.shift ? -1 : 1) + order.length) % order.length]!.focus();
      } else focused()?.key(event);
    },
  };
}

export function Entry(props: { node: () => Node; control?: number; edit: ReturnType<typeof editor>; change?: (text: string) => void }) {
  const { node, control, edit } = props;
  const [text, setText] = createSignal("");
  const [caret, move] = createSignal(0);
  const [width, setWidth] = createSignal(0);
  const incoming = createMemo(() => node().text ?? "");
  const pending: string[] = [];
  createEffect(() => {
    const value = incoming();
    const sent = pending.indexOf(value);
    if (sent >= 0) { pending.splice(0, sent + 1); return; }
    pending.length = 0;
    setText(value);
    move([...value].length);
  });
  const field: Field = {
    focus: () => edit.set(field),
    key(event) {
      const value = [...text()];
      const at = caret();
      switch (event.key) {
        case "Left": move(Math.max(0, at - 1)); return;
        case "Right": move(Math.min(at + 1, value.length)); return;
        case "Home": move(0); return;
        case "End": move(value.length); return;
        case "Return":
        case "KP_Enter":
          if (control && node().onSubmit) act(control, node().onSubmit, text());
          return;
        case "BackSpace":
          if (!at) return;
          value.splice(at - 1, 1);
          move(at - 1);
          break;
        case "Delete":
          if (at === value.length) return;
          value.splice(at, 1);
          break;
        default:
          if (event.ctrl || event.alt || event.logo || !event.text || event.text < " ") return;
          value.splice(at, 0, event.text);
          move(at + [...event.text].length);
      }
      setText(value.join(""));
      props.change?.(text());
      if (control && node().onChanged) {
        if (pending.length >= 32) pending.shift();
        pending.push(text());
        act(control, node().onChanged, text());
      }
    },
  };
  edit.add(field);
  const x = () => measureText([...text()].slice(0, caret()).join(""), { fontSize: 14 }).width;
  const offset = () => Math.max(0, x() + 1 - width());
  return <view class="px-3 py-2 rounded-xl bg-field" onClick={field.focus}>
    <view class="relative overflow-hidden h-5 items-center" onLayout={setWidth}>
      <view style={() => ({ fontSize: 14, shrink: 0, color: text() ? palette.ink : palette.quiet, x: -offset() })}>
        {() => text() || node().placeholder || node().label}
      </view>
      {() => edit.focused() === field && <view class="absolute w-px h-4 bg-ink" style={() => ({ inset: [2, null, null, x() - offset()] })} />}
    </view>
  </view>;
}
