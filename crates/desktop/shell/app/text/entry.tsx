import { createEffect, createMemo, createSignal, onCleanup, untrack, type Key } from "@lantharos/adler";

import { textCursor } from "../../../../../app/controls/text-input.tsx";
import { act, type Node } from "../extensions/state.ts";
import { textLine } from "./line.ts";
import { lineView } from "./view.tsx";

const PADDING = 12;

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
        const order = [...fields].filter((field) => !field.hidden?.());
        setTabbed(true);
        order[(order.indexOf(focused()!) + (back || event.shift ? -1 : 1) + order.length) % order.length]!.focus();
      } else focused()?.key(event);
    },
  };
}

interface EntryProps {
  node: () => Node;
  edit: ReturnType<typeof editor>;
  control?: number;
  fontSize?: number;
  maxLength?: number;
  selectOnOpen?: boolean;
  selectOnFocus?: boolean;
  hidden?: () => boolean;
  keys?: (event: Key) => boolean;
  change?: (text: string) => void;
  onFocus?: (focused: boolean) => void;
}

export function Entry(props: EntryProps) {
  const { node, control, edit } = props;
  const incoming = createMemo(() => node().text ?? "");
  const pending: string[] = [];
  const line = textLine({
    maxLength: props.maxLength,
    changed(text) {
      props.change?.(text);
      if (!control || !node().onChanged) return;
      if (pending.length >= 32) pending.shift();
      pending.push(text);
      act(control, node().onChanged, text);
    },
  });
  createEffect(() => {
    const value = incoming();
    const sent = pending.indexOf(value);
    if (sent >= 0) { pending.splice(0, sent + 1); return; }
    pending.length = 0;
    if (value !== untrack(line.text)) line.set(value, props.selectOnOpen);
  });
  const field: Field = {
    focus: () => edit.set(field),
    hidden: props.hidden,
    key(event) {
      if (props.keys?.(event)) return;
      if (event.key !== "Return" && event.key !== "KP_Enter") line.key(event);
      else if (control && node().onSubmit) act(control, node().onSubmit, line.text());
    },
  };
  edit.add(field);
  const focused = () => edit.focused() === field;
  createEffect(() => {
    const entered = focused();
    props.onFocus?.(entered);
    if (entered && props.selectOnFocus) untrack(line.selectAll);
  });
  const { view, placing } = lineView({
    line, fontSize: props.fontSize ?? 14, focused, placeholder: () => node().placeholder || node().label,
  });
  const drag = placing(PADDING);
  let placed = false;
  return <view class="rounded-xl bg-field" style={{ padding: [8, PADDING, 8, PADDING] }} onHover={textCursor()} onClick={() => edit.click(field)} onDrag={{
    ...drag,
    start(...at) {
      placed = !props.selectOnFocus || focused();
      edit.click(field);
      if (placed) drag.start?.(...at);
    },
    move(...by) {
      if (placed) drag.move?.(...by);
    },
  }}>{view}</view>;
}
