import { createEffect, createSignal, For, tw, untrack, type Child, type Key, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../../app/look/accent.ts";
import { Menu } from "../../../../../../../app/menu/menu.tsx";
import type { MenuEntry } from "../../../../../../../app/menu/entries.ts";
import { palette } from "../../../../../../../app/look/palette.ts";
import { Scroller } from "../../../../../../../app/controls/scroller.tsx";
import { Switch } from "../../../../../../../app/controls/switch.tsx";
import { wheelSteps } from "../../../../../../../app/input/wheel.ts";
import { Entry, type editor, type Field } from "../../../text/entry.tsx";
import { Glyph } from "../../../glyph.tsx";
import { suppliedPanel } from "../../frame/panel.ts";
import type { Draft, Moment } from "./draft.ts";
import { dayText, HALF_HOURS, readTime, stepTime, timeText } from "./when.ts";

type Editor = ReturnType<typeof editor>;

const row = tw("flex items-center gap-1.5 min-h-[40px]");
const label = tw("grow text-[13px] text-ink-72");
const value = tw("flex items-center gap-2 px-2 py-1.5 rounded-[10px] border-2");
const flush = { margin: [0, -10, 0, 0] } satisfies Style;
const option = tw("px-2.5 py-2 rounded-lg text-[13px] text-ink hover:bg-fill-12");
const time = tw("w-[88px] flex-col");
const hidden = tw("hidden");
const ROW = 32;

export function Row(props: { label: string; children: Child }) {
  return (
    <view style={row}>
      <view style={label}>{props.label}</view>
      {props.children}
    </view>
  );
}

export function Pressable(props: { edit: Editor; style?: () => Style; press: () => void; enter?: () => void; step?: (by: number) => void; focus?: () => void; children: Child }) {
  const { edit } = props;
  const field: Field = {
    focus: () => {
      edit.set(field);
      props.focus?.();
    },
    enter: props.enter,
    key(event) {
      if (event.key === "space") props.press();
      else if (event.key === "Up") props.step?.(-1);
      else if (event.key === "Down") props.step?.(1);
    },
  };
  edit.add(field);
  const ring = () => edit.focused() === field && edit.tabbed();
  return (
    <view
      style={() => ({ ...value, hover: { background: palette["fill-10"] }, ...props.style?.(), borderColor: ring() ? accent.focus : "#00000000" })}
      onClick={() => {
        edit.click(field);
        props.press();
      }}
    >
      {props.children}
    </view>
  );
}

export function Toggle(props: { edit: Editor; on: () => boolean; toggle: () => void }) {
  return (
    <Pressable edit={props.edit} press={props.toggle} style={() => ({ ...flush, hover: {} })}>
      <Switch on={props.on} />
    </Pressable>
  );
}

export function Choice(props: { edit: Editor; entries: () => MenuEntry[]; children: Child }) {
  const [open, setOpen] = createSignal(false);
  return (
    <Pressable edit={props.edit} press={() => setOpen(true)} style={() => flush}>
      {props.children}
      <Glyph name="pan-down" size={12} tint={palette["ink-60"]} />
      {() => open() && <Menu side="bottom" align="end" entries={props.entries} onClose={() => setOpen(false)} />}
    </Pressable>
  );
}

export function Day(props: { edit: Editor; draft: Draft; moment: Moment }) {
  const { draft, moment } = props;
  const picking = () => draft.picking() === moment;
  const choose = () => draft.setPicking(moment);
  return (
    <Pressable
      edit={props.edit}
      press={choose}
      focus={choose}
      step={(by) => draft.pickDay(moment, draft.day(moment) + by)}
      style={() => (picking() ? { background: accent.checked, hover: { background: accent.checked } } : {})}
    >
      <view class="text-[13px] text-ink">{() => dayText(draft.day(moment))}</view>
    </Pressable>
  );
}

export function Time(props: { edit: Editor; draft: Draft; moment: Moment; keys: (key: Key) => void }) {
  const { draft, moment } = props;
  const [open, setOpen] = createSignal(false);
  const list = suppliedPanel(() => open() || undefined);
  const [focused, setFocused] = createSignal(false);
  const [text, setText] = createSignal("");
  let restore = draft.hold();
  let from = 0;
  const pick = (minutes: number) => draft.pickTime(moment, minutes);
  const step = (by: number) => {
    pick(stepTime(draft.minutes(moment), by));
    setText(timeText(draft.minutes(moment)));
    restore = draft.hold();
  };
  createEffect(() => {
    if (!focused()) setText(timeText(draft.minutes(moment)));
  });
  return (
    <view style={() => (draft.allDay() ? hidden : time)} onScroll={wheelSteps(step)}>
      <Entry
        edit={props.edit}
        hidden={draft.allDay}
        fontSize={13}
        selectOnFocus
        node={() => ({ type: "entry", text: text() })}
        onFocus={(entered) => {
          setFocused(entered);
          restore = untrack(draft.hold);
          from = untrack(() => draft.minutes("start"));
          setOpen(entered && !untrack(props.edit.tabbed));
        }}
        change={(typed) => {
          setText(typed);
          const minutes = readTime(typed, from, moment === "end");
          restore();
          if (minutes !== undefined) pick(minutes);
        }}
        keys={(event) => {
          if (event.key !== "Up" && event.key !== "Down") return false;
          step(event.key === "Up" ? -1 : 1);
          return true;
        }}
      />
      <For each={list.items} by={() => "list"}>
        {() => (
          <popup
            side="bottom"
            align="end"
            gap={6}
            fluid={list.open}
            onKey={(key) => (key.key === "Escape" ? setOpen(false) : props.keys(key))}
            onClose={() => setOpen(false)}
          >
            <view class="w-[112px] h-[186px] flex-col p-1.5 rounded-2xl glass bg-glass border border-ink/10">
              <Scroller start={(Math.floor(untrack(() => draft.minutes(moment)) / 30) - 2) * ROW}>
                {HALF_HOURS.map((minutes) => (
                  <view
                    style={() => (draft.minutes(moment) === minutes ? { ...option, background: accent.button, color: accent.onButton } : option)}
                    onClick={() => {
                      pick(minutes);
                      props.edit.set(undefined);
                    }}
                  >
                    {timeText(minutes)}
                  </view>
                ))}
              </Scroller>
            </view>
          </popup>
        )}
      </For>
    </view>
  );
}
