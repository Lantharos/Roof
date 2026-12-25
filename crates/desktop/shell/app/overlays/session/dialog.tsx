import { createEffect, createMemo, createSignal, onKey, onKeyRelease, post, symbol, tw, untrack } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/palette.ts";
import { Checkbox } from "../../../../../../app/checkbox.tsx";
import { Spinner } from "../../spinner.tsx";
import { CONTENT, shownSeconds, updateLabel } from "./content.ts";
import { countdown } from "./countdown.ts";
import { install, stagedUpdate, type Kind, type Session, type Signal } from "./feeds.ts";
import { BusyApps, People } from "./lists.tsx";

const INTERVAL = 10;

const button = tw("h-[39px] grow items-center justify-center rounded-full border border-transparent bg-button hover:bg-button-hover active:bg-button-pressed");
const focusedButton = tw("h-[39px] grow items-center justify-center rounded-full border border-ink/35 bg-button hover:bg-button-hover active:bg-button-pressed");
const inertButton = tw("h-[39px] grow items-center justify-center rounded-full border border-transparent bg-button opacity-50");
const label = tw("text-sm font-medium text-ink");
const hiddenLabel = tw("text-sm font-medium text-ink opacity-0");

const BACK = new Set(["ISO_Left_Tab", "Up", "Left"]);
const FORWARD = new Set(["Tab", "Down", "Right"]);
const ACTIVATE = new Set(["Return", "KP_Enter", "space"]);

interface Choice {
  label: string;
  signal?: Signal;
  pick: () => void;
}

function Button(props: { choice: Choice; focused: () => boolean; installing: () => Signal | null }) {
  const { choice, focused, installing } = props;
  const spinning = () => !!installing() && installing() === choice.signal;
  const style = () => (installing() && !spinning() ? inertButton : focused() ? focusedButton : button);
  return (
    <view style={style} onClick={() => installing() || choice.pick()}>
      <view style={() => (spinning() ? hiddenLabel : label)}>{choice.label}</view>
      {() => spinning() && <view class="absolute inset-0 items-center justify-center"><Spinner size={16} /></view>}
    </view>
  );
}

export function Dialog(props: { session: Session }) {
  const { session } = props;
  const failed = () => install() === "failed";
  const kind = createMemo((): Kind => {
    const updating = session.kind === "update-restart" || (session.kind === "restart" && !!stagedUpdate()?.scheduled);
    if (!updating) return session.kind;
    return failed() ? "restart" : "update-restart";
  });
  const content = () => CONTENT[kind()];
  const { signal } = CONTENT[session.kind];
  const offered = createMemo(() => {
    const update = stagedUpdate();
    return content().offersUpdate && update && (update.prepared || update.scheduled) ? update : null;
  });
  const [chosen, choose] = createSignal<boolean | null>(null);
  const checked = () => !!offered() && (chosen() ?? !session.batteryLow);
  const [alternate, setAlternate] = createSignal(false);
  const [installing, setInstalling] = createSignal<Signal | null>(null);
  const offersBootOptions = session.bootOptions && signal === "ConfirmedReboot";

  const installs = (signal: Signal) =>
    offered() ? checked() && signal !== "ConfirmedLogout" : kind() === "update-restart";
  const confirm = (signal: Signal, bootOptions = false) => {
    const install = installs(signal);
    if (install) {
      stop();
      setInstalling(signal);
    }
    post("answer", { signal, install, bootOptions });
  };
  const cancel = () => post("answer", { signal: "Canceled" });
  const { left, stop } = countdown(session.seconds, () => confirm(signal));
  createEffect(() => {
    if (!failed()) return;
    untrack(() => {
      setInstalling(null);
      choose(false);
    });
  });
  const user = session.kind === "logout" ? session.user : null;
  const title = () => {
    const { title, titleWithUpdate } = content();
    return titleWithUpdate && checked() ? titleWithUpdate() : title(user);
  };
  const description = () => {
    if (installing()) return t("end-session-installing");
    if (failed()) return t("end-session-install-failed");
    return content().description(shownSeconds(session.seconds, left(), INTERVAL), user);
  };
  const warnsBattery = () => content().warnsBattery && session.batteryLow && (checked() || !!stagedUpdate()?.scheduled);

  const actions = session.actions;
  const powerChoices: Choice[] = actions
    ? [
        ...(actions.powerOff ? [{ label: t("end-session-power-off-button"), signal: "ConfirmedShutdown" as const, pick: () => confirm("ConfirmedShutdown") }] : []),
        ...(actions.restart ? [{ label: t("end-session-restart-button"), signal: "ConfirmedReboot" as const, pick: () => confirm("ConfirmedReboot") }] : []),
        ...(actions.suspend ? [{ label: t("end-session-suspend-button"), pick: () => post("suspend", {}) }] : []),
        ...(actions.logout ? [{ label: t("end-session-log-out-button"), pick: () => confirm("ConfirmedLogout") }] : []),
      ]
    : [];
  const cancelChoice: Choice = { label: t("end-session-cancel"), pick: cancel };
  const confirmChoice = (): Choice => ({ label: content().confirm(), signal, pick: () => confirm(signal) });
  const bootChoice: Choice = { label: t("end-session-boot-options"), signal, pick: () => confirm("ConfirmedReboot", true) };
  const choices = (): Choice[] =>
    session.kind === "power" ? [...powerChoices, cancelChoice] : [cancelChoice, offersBootOptions && alternate() ? bootChoice : confirmChoice()];

  const [focused, setFocused] = createSignal(choices().indexOf(cancelChoice));
  const move = (step: number) => setFocused((focused() + step + choices().length) % choices().length);
  const isFocused = (index: number) => () => focused() === index;

  onKey((key) => {
    if (installing()) return;
    if (key.key === "Escape") return cancel();
    if (key.key.startsWith("Alt")) return setAlternate(true);
    if (BACK.has(key.key) || (key.key === "Tab" && key.shift)) return move(-1);
    if (FORWARD.has(key.key)) return move(1);
    if (ACTIVATE.has(key.key)) choices()[focused()].pick();
  });
  onKeyRelease((key) => {
    if (key.key.startsWith("Alt")) setAlternate(false);
  });

  return (
    <view class="w-[458px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0">
      <view class="flex-col gap-4">
        <view class="flex-col gap-2">
          <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
            <image class="size-[22px]" src={symbol(CONTENT[session.kind].icon)} fit="contain" tint={palette.ink} />
          </view>
          <view class="text-[19px] font-semibold text-ink">{title}</view>
          <view class="text-sm text-muted">{description}</view>
          {() => {
            const update = offered();
            return update && !installing() && <Checkbox label={updateLabel(update.version)} checked={checked} toggle={() => choose(!checked())} />;
          }}
          {() => warnsBattery() && <view class="text-sm text-warning bg-warning-wash">{t("end-session-low-battery")}</view>}
        </view>
        {session.apps.length > 0 && <BusyApps apps={session.apps} />}
        {session.people.length > 0 && <People people={session.people} />}
      </view>
      {session.kind === "power" ? (
        <view class="flex-col gap-3">
          {choices().map((choice, index) => (
            <Button choice={choice} focused={isFocused(index)} installing={installing} />
          ))}
        </view>
      ) : (
        <view class="flex gap-3">
          <Button choice={cancelChoice} focused={isFocused(0)} installing={installing} />
          {() => <Button choice={choices()[1]} focused={isFocused(1)} installing={installing} />}
        </view>
      )}
    </view>
  );
}
