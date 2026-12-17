import { after, createEffect, createMemo, createSignal, measureText, onCleanup, type Key, type Style } from "@lantharos/adler";
import { palette } from "../../../../../../app/palette.ts";
import { clipboardText, copyText } from "../../pickers/index.ts";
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

export function Entry(props: { node: () => Node; selectOnOpen?: boolean; control?: number; edit: ReturnType<typeof editor>; change?: (text: string) => void }) {
  const { node, control, edit } = props;
  const [text, setText] = createSignal("");
  const [caret, move] = createSignal(0);
  const [anchor, select] = createSignal(0);
  const [width, setWidth] = createSignal(0);
  const incoming = createMemo(() => node().text ?? "");
  const pending: string[] = [];
  createEffect(() => {
    const value = incoming();
    const sent = pending.indexOf(value);
    if (sent >= 0) { pending.splice(0, sent + 1); return; }
    pending.length = 0;
    setText(value);
    const end = [...value].length;
    move(end);
    select(props.selectOnOpen ? 0 : end);
  });
  const field: Field = {
    focus: () => edit.set(field),
    key(event) {
      const value = [...text()];
      const first = Math.min(caret(), anchor());
      const last = Math.max(caret(), anchor());
      function navigate(to: number) {
        move(Math.max(0, Math.min(value.length, to)));
        if (!event.shift) select(caret());
      }
      if (event.ctrl && event.key === "a") {
        select(0);
        move(value.length);
        return;
      }
      if (event.ctrl && (event.key === "c" || event.key === "x")) {
        if (first === last) return;
        copyText(value.slice(first, last).join(""));
        if (event.key === "c") return;
      }
      let from = first;
      let to = last;
      let replacement = "";
      switch (event.key) {
        case "Left": return navigate(!event.shift && first !== last ? first : caret() - 1);
        case "Right": return navigate(!event.shift && first !== last ? last : caret() + 1);
        case "Home": return navigate(0);
        case "End": return navigate(value.length);
        case "Return":
        case "KP_Enter":
          if (control && node().onSubmit) act(control, node().onSubmit, text());
          return;
        case "BackSpace":
          if (from === to) from--;
          if (from < 0) return;
          break;
        case "Delete":
          if (from === to) to++;
          if (to > value.length) return;
          break;
        default:
          if (event.ctrl && event.key === "x") break;
          if (event.ctrl && event.key === "v") {
            replacement = clipboardText()?.replace(/[\r\n]+/g, " ") ?? "";
            if (!replacement) return;
          } else {
            if (event.ctrl || event.alt || event.logo || !event.text || event.text < " ") return;
            replacement = event.text;
          }
      }
      value.splice(from, to - from, replacement);
      move(from + [...replacement].length);
      select(caret());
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
  const position = (at: number) => measureText([...text()].slice(0, at).join(""), { fontSize: 14 }).width;
  const x = createMemo(() => position(caret()));
  const offset = () => Math.max(0, x() + 1 - width());
  return <view class="px-3 py-2 rounded-xl bg-field" onClick={field.focus}>
    <view class="relative overflow-hidden h-5 items-center" onLayout={setWidth}>
      {() => {
        if (edit.focused() !== field || anchor() === caret()) return;
        const start = position(anchor());
        return <view class="absolute h-5 rounded-sm bg-fill-20" style={{
          inset: [0, null, null, Math.min(start, x()) - offset()], width: Math.abs(start - x()),
        }} />;
      }}
      <view style={() => ({ fontSize: 14, shrink: 0, color: text() ? palette.ink : palette.quiet, x: -offset() })}>
        {() => text() || node().placeholder || node().label}
      </view>
      {() => edit.focused() === field && <view class="absolute w-px h-4 bg-ink" style={() => ({ inset: [2, null, null, x() - offset()] })} />}
    </view>
  </view>;
}
