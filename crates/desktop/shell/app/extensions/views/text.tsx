import { after, createEffect, createMemo, createSignal, measureText, onCleanup, untrack, type Key, type Style } from "@lantharos/adler";
import { Caret, textCursor } from "../../../../../../app/text-input.tsx";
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

export type Field = { focus(): void; key(event: Key): void; enter?: () => void; hidden?: () => boolean };
export function editor() {
  const fields = new Set<Field>();
  const [focused, set] = createSignal<Field | undefined>(undefined);
  const [tabbed, setTabbed] = createSignal(false);
  return {
    add(field: Field) {
      fields.add(field);
      if (fields.size === 1) set(field);
      onCleanup(() => {
        fields.delete(field);
        if (focused() === field) set([...fields][0]);
      });
    },
    focused, set, tabbed,
    click(field: Field) {
      setTabbed(false);
      field.focus();
    },
    key(event: Key) {
      if (!fields.size) return;
      const back = event.key === "ISO_Left_Tab";
      if (back || event.key === "Tab") {
        const order = [...fields].filter(field => !field.hidden?.());
        setTabbed(true);
        order[(order.indexOf(focused()!) + (back || event.shift ? -1 : 1) + order.length) % order.length]!.focus();
      } else focused()?.key(event);
    },
  };
}

export function Entry(props: { node: () => Node; selectOnOpen?: boolean; selectOnFocus?: boolean; keys?: (event: Key) => boolean; hidden?: () => boolean; onFocus?: (focused: boolean) => void; fontSize?: number; maxLength?: number; control?: number; edit: ReturnType<typeof editor>; change?: (text: string) => void }) {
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
    if (value === untrack(text)) return;
    setText(value);
    const end = [...value].length;
    move(end);
    select(props.selectOnOpen ? 0 : end);
  });
  const field: Field = {
    focus: () => edit.set(field),
    hidden: props.hidden,
    key(event) {
      if (props.keys?.(event)) return;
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
      const insert = [...replacement];
      if (props.maxLength !== undefined) {
        const available = props.maxLength - value.length + (to - from);
        if (insert.length > available) insert.length = Math.max(0, available);
      }
      value.splice(from, to - from, insert.join(""));
      move(from + insert.length);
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
  createEffect(() => {
    const focused = edit.focused() === field;
    props.onFocus?.(focused);
    if (focused && props.selectOnFocus) untrack(() => {
      select(0);
      move([...text()].length);
    });
  });
  const fontSize = props.fontSize ?? 14;
  const height = Math.ceil(fontSize * 1.4);
  const position = (at: number) => measureText([...text()].slice(0, at).join(""), { fontSize }).width;
  const x = createMemo(() => position(caret()));
  const offset = () => Math.max(0, x() + 1 - width());
  function indexAt(target: number) {
    let low = 0;
    let high = [...text()].length;
    while (low < high) {
      const mid = (low + high) >> 1;
      if (target < (position(mid) + position(mid + 1)) / 2) high = mid;
      else low = mid + 1;
    }
    return low;
  }
  let start = 0;
  let placing = false;
  return <view class="px-3 py-2 rounded-xl bg-field" onHover={textCursor()} onClick={() => edit.click(field)} onDrag={{
    start: x => {
      placing = !props.selectOnFocus || edit.focused() === field;
      edit.click(field);
      if (!placing) return;
      start = x - 12 + offset();
      move(indexAt(start));
      select(caret());
    },
    move: dx => { if (placing) move(indexAt(start + dx)); },
  }}>
    <view class="relative overflow-hidden items-center" style={{ height }} onLayout={setWidth}>
      {() => {
        if (edit.focused() !== field || anchor() === caret()) return;
        const start = position(anchor());
        return <view class="absolute rounded-sm bg-fill-20" style={{
          height, inset: [0, null, null, Math.min(start, x()) - offset()], width: Math.abs(start - x()),
        }} />;
      }}
      <view style={() => ({ fontSize, shrink: 0, color: text() ? palette.ink : palette.quiet, x: -offset() })}>
        {() => text() || node().placeholder || node().label}
      </view>
      {() => edit.focused() === field && anchor() === caret() && <Caret watch={caret} height={height - 4} left={() => Math.min(x() - offset(), width() - 2)} />}
    </view>
  </view>;
}
