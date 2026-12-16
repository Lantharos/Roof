import { t } from "../../../../../../app/i18n/index.ts";
import type { Kind, Signal } from "./feeds.ts";

export interface Content {
  icon: string;
  title: (user: string | null) => string;
  titleWithUpdate?: () => string;
  description: (seconds: number, user: string | null) => string;
  confirm: () => string;
  signal: Signal;
  offersUpdate: boolean;
  warnsBattery: boolean;
}

export const CONTENT: Record<Kind, Content> = {
  logout: {
    icon: "system-log-out",
    title: (user) => (user ? t("end-session-log-out-user", { userName: user }) : t("end-session-log-out-title")),
    description: (seconds, user) =>
      user ? t("end-session-log-out-user-countdown", { seconds, userName: user }) : t("end-session-log-out-countdown", { seconds }),
    confirm: () => t("end-session-log-out-button"),
    signal: "ConfirmedLogout",
    offersUpdate: false,
    warnsBattery: false,
  },
  shutdown: {
    icon: "system-shutdown",
    title: () => t("end-session-power-off-title"),
    titleWithUpdate: () => t("end-session-power-off-updates-title"),
    description: (seconds) => t("end-session-power-off-countdown", { seconds }),
    confirm: () => t("end-session-power-off-button"),
    signal: "ConfirmedShutdown",
    offersUpdate: true,
    warnsBattery: true,
  },
  restart: {
    icon: "system-reboot",
    title: () => t("end-session-restart-title"),
    titleWithUpdate: () => t("end-session-restart-updates-title"),
    description: (seconds) => t("end-session-restart-countdown", { seconds }),
    confirm: () => t("end-session-restart-button"),
    signal: "ConfirmedReboot",
    offersUpdate: true,
    warnsBattery: true,
  },
  "update-restart": {
    icon: "system-reboot",
    title: () => t("end-session-update-restart-title"),
    description: (seconds) => t("end-session-update-restart-countdown", { seconds }),
    confirm: () => t("end-session-update-restart-button"),
    signal: "ConfirmedReboot",
    offersUpdate: false,
    warnsBattery: true,
  },
  power: {
    icon: "system-shutdown",
    title: () => t("end-session-power-options-title"),
    description: () => t("end-session-power-options-description"),
    confirm: () => t("end-session-power-off-button"),
    signal: "ConfirmedShutdown",
    offersUpdate: true,
    warnsBattery: true,
  },
};

const NIGHTLY = "-nightly.";

export function updateLabel(version: string | null): string {
  if (!version) return t("end-session-install-updates");
  const [release, number] = version.split(NIGHTLY);
  return t("end-session-install-version", { version: number ? t("end-session-version-nightly", { release: release!, number }) : version });
}

export function shownSeconds(total: number, left: number, interval: number): number {
  let time = Math.ceil(left);
  if (time <= interval) return time;
  time += interval - 1;
  return time > total ? Math.ceil(total) : time - (time % interval);
}
