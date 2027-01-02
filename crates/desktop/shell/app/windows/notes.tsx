import { createEffect, createMemo, createSignal, For, measureText, untrack, type Accessor, type Style } from "@lantharos/adler";
import { feed, outputs, workspaces } from "@lantharos/adler/shell";

import { palette } from "../../../../../app/look/palette.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { editor, Entry } from "../text/entry.tsx";
import { boardShown } from "./board.ts";

interface Note {
  id: number;
  text: string;
}

interface Edit {
  id: number;
  x: number;
  y: number;
}

const typography: Style = { fontSize: 24, maxWidth: 520, color: palette.ink };
const editNote = feed<Edit>("board-note");

function Label(props: { note: Accessor<Note>; editing: Accessor<Edit | undefined> }) {
  const size = createMemo(() => {
    const text = measureText(props.note().text, typography);
    return { width: Math.ceil(text.width) + 12, height: Math.ceil(text.height) + 8 };
  });
  const hidden = createMemo(() => props.editing()?.id === props.note().id);
  return (
    <layer class="w-full h-full items-center justify-center" place={() => ({
      level: "bottom", anchor: ["top", "left"], exclusiveZone: -1, input: false, boardNote: props.note().id, ...size(),
    })}>
      <view style={() => ({ ...typography, opacity: hidden() ? 0 : 1 })}>{() => props.note().text}</view>
    </layer>
  );
}

function Write(props: { point: Edit; initial: string; close: (text?: string) => void }) {
  const { point, initial, close } = props;
  const screens = outputs();
  const screen = screens.find(o => point.x >= o.x && point.x < o.x + o.width && point.y >= o.y && point.y < o.y + o.height) ?? screens.find(o => o.main)!;
  const [text, setText] = createSignal(initial);
  const fieldStyle = (): Style => {
    const width = Math.min(screen.width, 548, Math.max(180, Math.ceil(measureText(text(), typography).width) + 40));
    const left = Math.max(0, Math.min(point.x - screen.x - 6, screen.width - width));
    return { width, inset: [top, null, null, left] };
  };
  const top = Math.max(0, Math.min(point.y - screen.y - 6, screen.height - 50));
  const fields = editor();
  const save = () => close(text().trim());
  return (
    <layer class="w-full h-full" place={() => ({
      output: screen.id, anchor: ["top", "bottom", "left", "right"], level: "overlay", width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive",
    })} onKey={key => {
      if (key.key === "Escape") close();
      else if (key.key === "Return" || key.key === "KP_Enter") save();
      else fields.key(key);
    }}>
      <view class="absolute inset-0" onClick={save} />
      <view class="absolute flex-col rounded-xl bg-paper" style={fieldStyle}>
        <Entry fontSize={typography.fontSize} maxLength={512} selectOnOpen node={() => ({ type: "entry", text: initial, placeholder: t("board-text") })} edit={fields} change={setText} />
      </view>
    </layer>
  );
}

export function BoardNotes() {
  const [notes, setNotes] = createSignal<Note[]>([]);
  const [editing, edit] = createSignal<Edit | undefined>(undefined);
  createEffect(() => {
    const point = editNote();
    if (point) edit(point);
  });
  const active = createMemo(() => boardShown() ? workspaces().active : null);
  createEffect(() => {
    active();
    edit(undefined);
  });
  return <>
    <For each={notes} by={note => note.id}>{note => <Label note={note} editing={editing} />}</For>
    {() => {
      const point = editing();
      if (!point) return;
      const { id } = point;
      const initial = untrack(notes).find(note => note.id === id)?.text ?? "";
      function close(text?: string) {
        edit(undefined);
        if (text === undefined || text === initial) return;
        if (!text) setNotes(list => list.filter(note => note.id !== id));
        else if (initial) setNotes(list => list.map(note => note.id === id ? { id, text } : note));
        else setNotes(list => [...list, { id, text }]);
      }
      return <Write point={point} initial={initial} close={close} />;
    }}
  </>;
}
