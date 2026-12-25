import { createMemo, createSignal, onKey, onKeyRelease, post, symbol, tw } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/palette.ts";
import { Checkbox } from "../../../../../../app/checkbox.tsx";
import { CONTENT, shownSeconds, updateLabel } from "./content.ts";
import { countdown } from "./countdown.ts";
import { stagedUpdate, type Kind, type Session, type Signal } from "./feeds.ts";
import { BusyApps, People } from "./lists.tsx";

const INTERVAL = 10;

const button = tw("h-[39px] grow items-center justify-center rounded-full border border-transparent bg-button hover:bg-button-hover active:bg-button-pressed");
const focusedButton = tw("h-[39px] grow items-center justify-center rounded-full border border-ink/35 bg-button hover:bg-button-hover active:bg-button-pressed");

const BACK = new Set(["ISO_Left_Tab", "Up", "Left"]);
const FORWARD = new Set(["Tab", "Down", "Right"]);
const ACTIVATE = new Set(["Return", "KP_Enter", "space"]);

interface Choice {
  label: string;
  pick: () => void;
}

function Button(props: { choice: Choice; focused: () => boolean }) {
  return (
    <view style={() => (props.focused() ? focusedButton : button)} onClick={props.choice.pick}>
      <view class="text-sm font-medium text-ink">{props.choice.label}</view>
    </view>
  );
}

export function Dialog(props: { session: Session }) {
  const { session } = props;
  const kind = createMemo((): Kind => (session.kind === "restart" && stagedUpdate()?.scheduled ? "update-restart" : session.kind));
  const content = () => CONTENT[kind()];
  const { signal } = CONTENT[session.kind];
  const offered = createMemo(() => {
    const update = stagedUpdate();
    return content().offersUpdate && update && (update.prepared || update.scheduled) ? update : null;
  });
  const [chosen, choose] = createSignal<boolean | null>(null);
  const checked = () => !!offered() && (chosen() ?? !session.batteryLow);
  const [alternate, setAlternate] = createSignal(false);
  const offersBootOptions = session.bootOptions && signal === "ConfirmedReboot";

  const installs = (signal: Signal) =>
    offered() ? checked() && signal !== "ConfirmedLogout" : kind() === "update-restart";
  const confirm = (signal: Signal, bootOptions = false) => post("answer", { signal, install: installs(signal), bootOptions });
  const cancel = () => post("answer", { signal: "Canceled" });
  const left = countdown(session.seconds, () => confirm(signal));
  const user = session.kind === "logout" ? session.user : null;
  const title = () => {
    const { title, titleWithUpdate } = content();
    return titleWithUpdate && checked() ? titleWithUpdate() : title(user);
  };
  const description = () => content().description(shownSeconds(session.seconds, left(), INTERVAL), user);
  const warnsBattery = () => content().warnsBattery && session.batteryLow && (checked() || !!stagedUpdate()?.scheduled);

  const actions = session.actions;
  const powerChoices: Choice[] = actions
    ? [
        ...(actions.powerOff ? [{ label: t("end-session-power-off-button"), pick: () => confirm("ConfirmedShutdown") }] : []),
        ...(actions.restart ? [{ label: t("end-session-restart-button"), pick: () => confirm("ConfirmedReboot") }] : []),
        ...(actions.suspend ? [{ label: t("end-session-suspend-button"), pick: () => post("suspend", {}) }] : []),
        ...(actions.logout ? [{ label: t("end-session-log-out-button"), pick: () => confirm("ConfirmedLogout") }] : []),
      ]
    : [];
  const cancelChoice: Choice = { label: t("end-session-cancel"), pick: cancel };
  const confirmChoice = (): Choice => ({ label: content().confirm(), pick: () => confirm(signal) });
  const bootChoice: Choice = { label: t("end-session-boot-options"), pick: () => confirm("ConfirmedReboot", true) };
  const choices = (): Choice[] =>
    session.kind === "power" ? [...powerChoices, cancelChoice] : [cancelChoice, offersBootOptions && alternate() ? bootChoice : confirmChoice()];

  const [focused, setFocused] = createSignal(choices().indexOf(cancelChoice));
  const move = (step: number) => setFocused((focused() + step + choices().length) % choices().length);
  const isFocused = (index: number) => () => focused() === index;

  onKey((key) => {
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
            return update && <Checkbox label={updateLabel(update.version)} checked={checked} toggle={() => choose(!checked())} />;
          }}
          {() => warnsBattery() && <view class="text-sm text-warning bg-warning-wash">{t("end-session-low-battery")}</view>}
        </view>
        {session.apps.length > 0 && <BusyApps apps={session.apps} />}
        {session.people.length > 0 && <People people={session.people} />}
      </view>
      {session.kind === "power" ? (
        <view class="flex-col gap-3">
          {choices().map((choice, index) => (
            <Button choice={choice} focused={isFocused(index)} />
          ))}
        </view>
      ) : (
        <view class="flex gap-3">
          <Button choice={cancelChoice} focused={isFocused(0)} />
          {() => <Button choice={choices()[1]} focused={isFocused(1)} />}
        </view>
      )}
    </view>
  );
}
