import { createEffect, createMemo, createSignal, untrack } from "@lantharos/adler";

import { desktop, field, levels, type ModelKey, type ModelLevel } from "./feeds.ts";
import { columns, unitFor } from "./geometry.ts";
import { levelFromHints, offersEmoji } from "./hints.ts";
import { Key, keyLook, type KeyHandlers } from "./key.tsx";
import { Languages } from "./languages.tsx";
import { BACKSPACE, clearModifiers, keyDown, keyUp, modifiers, tapKeyval, toggleModifier, type } from "./typing.ts";

const SHIFT_ICON = "osk-shift-symbolic";
const CAPS_ICON = "osk-caps-lock-symbolic";

export function Keyboard(props: { hide: () => void; openEmoji: () => void }) {
  const [level, setLevel] = createSignal("default");
  const [latched, setLatched] = createSignal(false);
  const [choosingLanguage, setChoosingLanguage] = createSignal(false);

  const shown = createMemo<ModelLevel | undefined>(() => {
    const all = levels()?.levels ?? [];
    return all.find((candidate) => candidate.level === level()) ?? all[0];
  });
  const hasShift = () => !!levels()?.levels.some((candidate) => candidate.level === "shift");
  const emojiOffered = createMemo(() => offersEmoji(field()?.purpose ?? 0));

  const switchLevel = (next: string) => {
    if (next !== level()) clearModifiers();
    setLevel(next);
  };

  createEffect(() => {
    levels();
    untrack(() => {
      setLatched(false);
      switchLevel("default");
    });
  });

  let lastHinted: string | null = null;
  createEffect(() => {
    const current = field();
    if (!current?.active) return;
    untrack(() => {
      const hinted = levelFromHints(current.hints, current.before, hasShift());
      const previous = lastHinted;
      lastHinted = hinted;
      if (latched() || hinted === previous) return;
      if (hinted) switchLevel(hinted);
      else if (level() === previous) switchLevel("default");
    });
  });

  const typed = () => {
    if (!latched() && level() === "shift" && !(field()?.hints ?? 0)) switchLevel("default");
  };

  const handlersFor = (key: ModelKey): KeyHandlers => {
    const keyval = key.keyval ? parseInt(key.keyval, 16) : 0;
    switch (key.action) {
      case "hide":
        return { tap: props.hide };
      case "emoji":
        return { tap: props.openEmoji };
      case "languageMenu":
        return { tap: () => setChoosingLanguage(true) };
      case "modifier":
        return { tap: () => toggleModifier(keyval) };
      case "delete":
        return { tap: () => {}, down: () => keyDown(BACKSPACE), up: () => keyUp(BACKSPACE) };
      case "levelSwitch":
        return {
          tap: () => {
            setLatched(false);
            switchLevel(key.level!);
          },
          hold: () => {
            if (key.level !== "shift") return;
            switchLevel("shift");
            setLatched(true);
          },
        };
    }
    if (keyval >= 0x1000000) return { tap: () => type(String.fromCodePoint(keyval - 0x1000000)) };
    if (keyval) return { tap: () => tapKeyval(keyval) };
    return {
      tap: () => {
        type(key.strings?.[0] ?? "");
        typed();
      },
    };
  };

  const isLatched = (key: ModelKey) => () => {
    if (key.action === "modifier") return modifiers().includes(parseInt(key.keyval!, 16));
    return key.action === "levelSwitch" && key.iconName === SHIFT_ICON && latched();
  };

  const iconFor = (key: ModelKey) => () => (key.iconName === SHIFT_ICON && latched() ? CAPS_ICON : key.iconName);

  const rows = () => {
    const current = shown();
    if (!current) return null;
    const unit = () => unitFor(current);
    return current.rows.map((row) => (
      <view class="flex-row" style={() => ({ width: columns(current) * unit() })}>
        {visibleKeys(row, emojiOffered()).map((key) => (
          <Key
            model={key}
            unit={unit}
            look={keyLook(key, isLatched(key))}
            icon={iconFor(key)}
            alternates={key.strings?.slice(1)}
            onAlternate={(text) => {
              type(text);
              typed();
            }}
            handlers={handlersFor(key)}
          />
        ))}
      </view>
    ));
  };

  return (
    <view class="flex-col items-center justify-center grow">
      {rows}
      {() =>
        choosingLanguage() && <Languages layouts={desktop()?.layouts ?? []} close={() => setChoosingLanguage(false)} />
      }
    </view>
  );
}

function visibleKeys(row: ModelKey[], emojiOffered: boolean): ModelKey[] {
  const shown: ModelKey[] = [];
  let spare = 0;
  for (const key of row) {
    if (key.action === "emoji" && !emojiOffered) {
      spare += key.width ?? 1;
      continue;
    }
    shown.push(spare > 0 ? { ...key, width: (key.width ?? 1) + spare } : key);
    spare = 0;
  }
  return shown;
}
