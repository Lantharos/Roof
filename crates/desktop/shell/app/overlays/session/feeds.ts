import { feed } from "@lantharos/adler/shell";

export type Kind = "logout" | "shutdown" | "restart" | "update-restart" | "power";

export type Signal = "ConfirmedLogout" | "ConfirmedShutdown" | "ConfirmedReboot";

export interface PowerActions {
  powerOff: boolean;
  restart: boolean;
  suspend: boolean;
  logout: boolean;
}

export interface StagedUpdate {
  version: string | null;
  scheduled: boolean;
  prepared: boolean;
}

export interface BusyApp {
  id: string;
  reason: string;
}

export interface Person {
  name: string;
  icon: string | null;
  remote: boolean;
  console: boolean;
}

export interface Session {
  kind: Kind;
  seconds: number;
  user: string | null;
  apps: BusyApp[];
  people: Person[];
  batteryLow: boolean;
  bootOptions: boolean;
  actions: PowerActions | null;
}

export const session = feed<Session>("session");
export const stagedUpdate = feed<StagedUpdate>("session-update");
export const install = feed<"installing" | "failed">("session-install");
