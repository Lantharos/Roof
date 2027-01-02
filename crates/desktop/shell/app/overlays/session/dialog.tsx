import { type Accessor, createEffect, createMemo, createSignal, onKey, onKeyRelease, symbol, untrack } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { Checkbox } from "../../../../../../app/controls/checkbox.tsx";
import { Button, navigateChoices, type Choice as DialogChoice } from "../choices.tsx";
import { CONTENT, shownSeconds, updateLabel } from "./content.ts";
import { countdown } from "./countdown.ts";
import { install, stagedUpdate, type Kind, type Session, type Signal } from "./feeds.ts";
import { BusyApps, People } from "./lists.tsx";

const INTERVAL = 10;

interface Choice extends DialogChoice {
  signal?: Signal;
}

interface DialogProps {
  session: Session;
  leaving: Accessor<boolean>;
  leaveMs: number;
}

export function Dialog({ session, leaving, leaveMs }: DialogProps) {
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
    if (leaving()) stop();
  });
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

  const inert = () => !!installing();
  const working = (choice: Choice) => () => inert() && installing() === choice.signal;
  const isFocused = navigateChoices(choices, choices().indexOf(cancelChoice), cancel, inert);

  onKey((key) => {
    if (!installing() && key.key.startsWith("Alt")) setAlternate(true);
  });
  onKeyRelease((key) => {
    if (key.key.startsWith("Alt")) setAlternate(false);
  });

  return (<>
    <view class="absolute inset-0" onClick={() => !inert() && cancel()} />
    <view
      class="w-[458px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0 starting:scale-90"
      style={() => (leaving() ? { opacity: 0, scale: 0.94, settle: "smooth", settleDuration: leaveMs } : { opacity: 1, scale: 1, settle: "arrive" })}
    >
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
            <Button choice={choice} focused={isFocused(index)} inert={inert} working={working(choice)} />
          ))}
        </view>
      ) : (
        <view class="flex gap-3">
          <Button choice={cancelChoice} focused={isFocused(0)} inert={inert} />
          {() => <Button choice={choices()[1]} focused={isFocused(1)} inert={inert} working={working(choices()[1])} />}
        </view>
      )}
    </view>
  </>);
}
