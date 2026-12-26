import { createEffect, createSignal, onKey, untrack, type Accessor } from "@lantharos/adler";

import { Checkbox } from "../../../../../app/controls/checkbox.tsx";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import { Field } from "../../../../../app/sign-in/field.tsx";
import { shaker } from "../../../../../app/sign-in/shake.ts";
import type { Choice } from "../dialog.tsx";
import { say, type KeyringRequest } from "./request.ts";

const printable = (text: string | null) => !!text && /^\P{C}+$/u.test(text) && text.trim() !== "";
const FULL_SCORE = 100;

type Focus = "entry" | "confirmation";

function Quality(props: { score: Accessor<number> }) {
  const share = () => Math.min(FULL_SCORE, Math.abs(props.score())) / FULL_SCORE;
  return (
    <view style={{ width: "100%", height: 4, radius: 2, background: palette["fill-20"] }}>
      <view
        style={() => ({
          width: `${share() * 100}%`,
          height: 4,
          radius: 2,
          background: props.score() < 0 ? palette.danger : palette.ink,
          settle: "snappy",
        })}
      />
    </view>
  );
}

/**
 * Asks for a password or passphrase, which goes straight to the program that
 * asked, and asks again in place when that program says it didn't work.
 */
export function passwordParts(asked: Accessor<KeyringRequest>, measured: Accessor<boolean>, score: Accessor<number>, retries: Accessor<number>) {
  const [entry, setEntry] = createSignal("");
  const [confirmation, setConfirmation] = createSignal("");
  const [focus, setFocus] = createSignal<Focus>("entry");
  const [revealed, setRevealed] = createSignal(false);
  const [busy, setBusy] = createSignal(false);
  const [save, setSave] = createSignal(false);
  const entryShake = shaker();
  const confirmationShake = shaker();
  const request = asked();

  createEffect(() => {
    if (!retries()) return;
    untrack(() => {
      setBusy(false);
      setFocus("entry");
      if (asked().warning) entryShake.shake();
    });
  });

  const text = (field: Focus) => (field === "entry" ? entry : confirmation);
  const write = (field: Focus, value: string) => {
    if (field === "confirmation") return setConfirmation(value);
    setEntry(value);
    if (measured()) say({ measure: value });
  };

  const submit = () => {
    if (busy() || !entry()) return;
    if (asked().confirm && confirmation() !== entry()) {
      setConfirmation("");
      setFocus("confirmation");
      return confirmationShake.shake();
    }
    say({ entered: entry(), remember: save() });
    setBusy(true);
    setEntry("");
    setConfirmation("");
    setRevealed(false);
  };
  const advance = () => {
    if (focus() === "entry" && asked().confirm) return setFocus("confirmation");
    submit();
  };

  onKey((key) => {
    if (busy()) return;
    const field = focus();
    const typed = text(field)();
    if (key.key === "Return" || key.key === "KP_Enter") return;
    if (key.key === "Tab" && asked().confirm) return setFocus(field === "entry" ? "confirmation" : "entry");
    if (key.key === "BackSpace") return write(field, key.ctrl ? "" : [...typed].slice(0, -1).join(""));
    if (key.ctrl && key.key === "u") return write(field, "");
    if (!printable(key.text) || key.ctrl || key.alt || key.logo) return;
    if (asked().numeric && !/^\d+$/.test(key.text!)) return;
    write(field, typed + key.text);
  });

  const field = (which: Focus, hint: Accessor<string>, offset: Accessor<number>) => (
    <Field
      text={text(which)}
      hint={hint}
      secret={() => true}
      revealed={revealed}
      waiting={busy}
      offset={offset}
      wide
      focused={() => focus() === which}
      focus={() => setFocus(which)}
      reveal={() => setRevealed(!revealed())}
      submit={advance}
    />
  );

  const body = (
    <view class="flex-col gap-3">
      {field("entry", () => asked().label || t("keyring-password"), entryShake.offset)}
      {() => measured() && <Quality score={score} />}
      {() => asked().confirm && field("confirmation", () => t("keyring-confirm"), confirmationShake.offset)}
      {() => asked().fingerprint && <view class="text-sm font-medium text-ink-78">{t("keyring-fingerprint-alternative")}</view>}
      {request.remember && <Checkbox label={t("keyring-save")} checked={save} toggle={() => setSave(!save())} />}
    </view>
  );
  const choices = (): Choice[] => [
    { label: asked().cancel || t("keyring-cancel"), pick: () => say({ denied: true, remember: save() }) },
    { label: asked().continue || t("keyring-unlock"), pick: advance, enabled: () => !busy() && entry() !== "", suggested: true },
  ];
  return { body, choices };
}
