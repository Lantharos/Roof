import { createSignal, onKey, onKeyRelease, post, symbol } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/palette.ts";
import { Checkbox } from "../../../../../../app/checkbox.tsx";
import { Button, navigateChoices, type Choice } from "../choices.tsx";
import { CONTENT, shownSeconds, updateLabel } from "./content.ts";
import { countdown } from "./countdown.ts";
import type { Kind, Session, Signal } from "./feeds.ts";
import { BusyApps, People } from "./lists.tsx";

const INTERVAL = 10;

function kindOf(session: Session): Kind {
  return session.kind === "restart" && session.update?.scheduled ? "update-restart" : session.kind;
}

export function Dialog(props: { session: Session }) {
  const { session } = props;
  const kind = kindOf(session);
  const content = CONTENT[kind];
  const update = session.update;
  const offersUpdate = content.offersUpdate && !!update && (update.prepared || update.scheduled);
  const [checked, setChecked] = createSignal(offersUpdate && !session.batteryLow);
  const [alternate, setAlternate] = createSignal(false);
  const offersBootOptions = session.bootOptions && content.signal === "ConfirmedReboot" && kind !== "power";

  const installs = (signal: Signal) =>
    offersUpdate ? checked() && signal !== "ConfirmedLogout" : kind === "update-restart";
  const confirm = (signal: Signal, bootOptions = false) => post("answer", { signal, install: installs(signal), bootOptions });
  const cancel = () => post("answer", { signal: "Canceled" });
  const left = countdown(session.seconds, () => confirm(content.signal));
  const user = kind === "logout" ? session.user : null;
  const title = () => (content.titleWithUpdate && checked() ? content.titleWithUpdate() : content.title(user));
  const description = () => content.description(shownSeconds(session.seconds, left(), INTERVAL), user);
  const warnsBattery = () => content.warnsBattery && session.batteryLow && (checked() || !!update?.scheduled);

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
  const confirmChoice: Choice = { label: content.confirm(), pick: () => confirm(content.signal) };
  const bootChoice: Choice = { label: t("end-session-boot-options"), pick: () => confirm("ConfirmedReboot", true) };
  const choices = (): Choice[] =>
    kind === "power" ? [...powerChoices, cancelChoice] : [cancelChoice, offersBootOptions && alternate() ? bootChoice : confirmChoice];

  const isFocused = navigateChoices(choices, choices().indexOf(cancelChoice), cancel);

  onKey((key) => {
    if (key.key.startsWith("Alt")) setAlternate(true);
  });
  onKeyRelease((key) => {
    if (key.key.startsWith("Alt")) setAlternate(false);
  });

  return (
    <view class="w-[458px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0">
      <view class="flex-col gap-4">
        <view class="flex-col gap-2">
          <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
            <image class="size-[22px]" src={symbol(content.icon)} fit="contain" tint={palette.ink} />
          </view>
          <view class="text-[19px] font-semibold text-ink">{title}</view>
          <view class="text-sm text-muted">{description}</view>
          {offersUpdate && <Checkbox label={updateLabel(update.version)} checked={checked} toggle={() => setChecked(!checked())} />}
          {() => warnsBattery() && <view class="text-sm text-warning bg-warning-wash">{t("end-session-low-battery")}</view>}
        </view>
        {session.apps.length > 0 && <BusyApps apps={session.apps} />}
        {session.people.length > 0 && <People people={session.people} />}
      </view>
      {kind === "power" ? (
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
