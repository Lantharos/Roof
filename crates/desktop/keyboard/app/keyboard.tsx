import { createEffect, createMemo, createSignal, untrack } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { desktop, field, levels, type ModelKey, type ModelLevel } from "./feeds.ts";
import { columns, unitFor } from "./geometry.ts";
import { levelFromHints, offersEmoji } from "./hints.ts";
import { Key, keyLook, type KeyHandlers } from "./key.tsx";
import { Languages } from "./languages.tsx";
import { BACKSPACE, clearModifiers, keyDown, keyUp, modifiers, tapKeyval, toggleModifier, type } from "./typing.ts";

const SHIFT_ICON = "osk-shift-symbolic";
const CAPS_ICON = "osk-caps-lock-symbolic";

export interface LocalInput {
  insert(text: string): void;
  erase(): void;
  submit(): void;
  language(): void;
}

type KeyboardProps = { hide: () => void } & ({ local: LocalInput } | { openEmoji: () => void });

export function Keyboard(props: KeyboardProps) {
  const local = "local" in props ? props.local : null;
  const insert = local ? local.insert : type;
  const [choices, setChoices] = createSignal<string[]>([]);
  const [level, setLevel] = createSignal("default");
  const [latched, setLatched] = createSignal(false);
  const [erasing, setErasing] = createSignal(false);
  const [choosingLanguage, setChoosingLanguage] = createSignal(false);

  const shown = createMemo<ModelLevel | undefined>(() => {
    const all = levels()?.levels ?? [];
    return all.find((candidate) => candidate.level === level()) ?? all[0];
  });
  const hasShift = () => !!levels()?.levels.some((candidate) => candidate.level === "shift");
  const emojiOffered = createMemo(() => !local && offersEmoji(field()?.purpose ?? 0));

  const switchLevel = (next: string) => {
    if (next !== level()) clearModifiers();
    setLevel(next);
  };

  let lastHinted: string | null = null;
  const followHints = (typed: string) => {
    lastHinted = levelFromHints(field()?.hints ?? 0, (field()?.before ?? "") + typed, hasShift());
    switchLevel(lastHinted ?? "default");
  };

  createEffect(() => {
    levels();
    untrack(() => {
      setChoices([]);
      setLatched(false);
      followHints("");
    });
  });

  createEffect(() => {
    const current = field();
    if (!current?.active || erasing()) return;
    untrack(() => {
      const hinted = levelFromHints(current.hints, current.before, hasShift());
      const previous = lastHinted;
      lastHinted = hinted;
      if (latched() || hinted === previous) return;
      if (hinted) switchLevel(hinted);
      else if (level() === previous) switchLevel("default");
    });
  });

  const typed = (text: string) => {
    if (!latched() && level() === "shift") followHints(text);
  };

  const heard = (key: ModelKey, handlers: KeyHandlers): KeyHandlers => {
    if (local) return handlers;
    const sound = key.action === "delete" ? "keyboard-tap-delete" : key.strings?.[0] === " " ? "keyboard-tap-space" : "keyboard-tap";
    return {
      ...handlers,
      up: () => {
        handlers.up?.();
        if (desktop()?.keySounds) post("sound", sound);
      },
    };
  };

  const handlersFor = (key: ModelKey): KeyHandlers => {
    const keyval = key.keyval ? parseInt(key.keyval, 16) : 0;
    switch (key.action) {
      case "hide":
        return { tap: props.hide };
      case "emoji":
        return { tap: "openEmoji" in props ? props.openEmoji : props.hide };
      case "languageMenu":
        return { tap: local ? local.language : () => setChoosingLanguage(true) };
      case "modifier":
        return { tap: () => toggleModifier(keyval) };
      case "delete":
        if (local) return { tap: local.erase };
        return {
          tap: () => {},
          down: () => {
            setErasing(true);
            keyDown(BACKSPACE);
          },
          up: () => {
            keyUp(BACKSPACE);
            setErasing(false);
          },
        };
      case "levelSwitch":
        return {
          tap: () => {
            setLatched(false);
            switchLevel(key.level!);
          },
          hold:
            key.level === "shift"
              ? () => {
                  switchLevel("shift");
                  setLatched(true);
                }
              : undefined,
        };
    }
    if (keyval >= 0x1000000) return { tap: () => insert(String.fromCodePoint(keyval - 0x1000000)) };
    if (local && keyval === BACKSPACE) return { tap: local.erase };
    if (local && keyval === 0xff0d) return { tap: local.submit };
    if (!local && keyval) return { tap: () => tapKeyval(keyval) };
    return {
      tap: () => {
        const text = key.strings?.[0] ?? "";
        insert(text);
        typed(text);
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
    const totalColumns = columns(current);
    const unit = createMemo(() => unitFor(current));
    return current.rows.map((row) => (
      <view class="flex-row" style={() => ({ width: totalColumns * unit() })}>
        {visibleKeys(row, emojiOffered()).map((key) => (
          <Key
            model={key}
            unit={unit}
            look={keyLook(key, isLatched(key))}
            icon={iconFor(key)}
            alternates={key.strings?.slice(1)}
            chooseInline={local ? setChoices : undefined}
            onAlternate={(text) => {
              insert(text);
              typed(text);
            }}
            handlers={heard(key, handlersFor(key))}
          />
        ))}
      </view>
    ));
  };

  return (
    <view class="flex-col items-center justify-center grow">
      {() =>
        choices().length ? (
          <view class="absolute inset-0 flex-row flex-wrap items-center justify-center" onClick={() => setChoices([])}>
            {choices().map((text) => (
              <view
                class="m-1 w-12 h-12 items-center justify-center rounded-xl bg-button active:bg-button-pressed text-[20px] font-semibold text-ink"
                onClick={() => {
                  insert(text);
                  typed(text);
                  setChoices([]);
                }}
              >
                {text}
              </view>
            ))}
          </view>
        ) : rows()
      }
      <Languages open={choosingLanguage} close={() => setChoosingLanguage(false)} />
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
