import type { Kind, Signal } from "./feeds.ts";

export interface Content {
  icon: string;
  title: (user: string | null) => string;
  titleWithUpdate?: string;
  description: (seconds: number, user: string | null) => string;
  confirm: string;
  signal: Signal;
  offersUpdate: boolean;
  warnsBattery: boolean;
}

const seconds = (count: number) => (count === 1 ? `In ${count} second` : `In ${count} seconds`);

export const CONTENT: Record<Kind, Content> = {
  logout: {
    icon: "system-log-out",
    title: (user) => (user ? `Sign out ${user}?` : "Sign out?"),
    description: (count, user) =>
      `${seconds(count)}, open apps close and ${user ? `${user} goes` : "you go"} back to the login screen.`,
    confirm: "Sign out",
    signal: "ConfirmedLogout",
    offersUpdate: false,
    warnsBattery: false,
  },
  shutdown: {
    icon: "system-shutdown",
    title: () => "Turn off the computer?",
    titleWithUpdate: "Install the update and turn off the computer?",
    description: (count) => `${seconds(count)}, open apps close and the computer turns off.`,
    confirm: "Power off",
    signal: "ConfirmedShutdown",
    offersUpdate: true,
    warnsBattery: true,
  },
  restart: {
    icon: "system-reboot",
    title: () => "Restart the computer?",
    titleWithUpdate: "Install the update and restart?",
    description: (count) => `${seconds(count)}, open apps close and the computer restarts.`,
    confirm: "Restart",
    signal: "ConfirmedReboot",
    offersUpdate: true,
    warnsBattery: true,
  },
  "update-restart": {
    icon: "system-reboot",
    title: () => "Restart and install the update?",
    description: (count) => `${seconds(count)}, open apps close and the computer restarts to install the update.`,
    confirm: "Restart and install",
    signal: "ConfirmedReboot",
    offersUpdate: false,
    warnsBattery: true,
  },
  power: {
    icon: "system-shutdown",
    title: () => "What should the computer do?",
    description: () => "You pressed the power button.",
    confirm: "Power off",
    signal: "ConfirmedShutdown",
    offersUpdate: true,
    warnsBattery: true,
  },
};

const NIGHTLY = "-nightly.";

export function updateLabel(version: string | null): string {
  if (!version) return "Install the update that’s ready";
  const [release, number] = version.split(NIGHTLY);
  return `Install version ${number ? `${release} Nightly ${number}` : version}`;
}

export function shownSeconds(total: number, left: number, interval: number): number {
  let time = Math.ceil(left);
  if (time <= interval) return time;
  time += interval - 1;
  return time > total ? Math.ceil(total) : time - (time % interval);
}
