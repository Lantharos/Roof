import { createEffect, createMemo, createSignal, onCleanup, type Key } from "@lantharos/adler";

import { textCursor } from "../../../../../app/text-input.tsx";
import { act, type Node } from "../extensions/state.ts";
import { textLine } from "./line.ts";
import { lineView } from "./view.tsx";

const PADDING = 12;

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

export function Entry(props: { node: () => Node; selectOnOpen?: boolean; fontSize?: number; maxLength?: number; control?: number; edit: ReturnType<typeof editor>; change?: (text: string) => void }) {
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
    line.set(value, props.selectOnOpen);
  });
  const field: Field = {
    focus: () => edit.set(field),
    key(event) {
      if (event.key !== "Return" && event.key !== "KP_Enter") line.key(event);
      else if (control && node().onSubmit) act(control, node().onSubmit, line.text());
    },
  };
  edit.add(field);
  const { view, placing } = lineView({
    line, fontSize: props.fontSize ?? 14, focused: () => edit.focused() === field, placeholder: () => node().placeholder || node().label,
  });
  const drag = placing(PADDING);
  return <view class="rounded-xl bg-field" style={{ padding: [8, PADDING, 8, PADDING] }} onHover={textCursor()} onClick={field.focus} onDrag={{
    ...drag,
    start(...at) {
      field.focus();
      drag.start?.(...at);
    },
  }}>{view}</view>;
}
