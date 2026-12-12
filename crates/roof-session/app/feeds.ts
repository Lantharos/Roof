import { feed } from "@lantharos/adler";

export type Ending = "logout" | "shutdown" | "restart";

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
  ending: Ending;
  user: string | null;
  update: StagedUpdate | null;
  apps: BusyApp[];
  people: Person[];
  batteryLow: boolean;
  bootOptions: boolean;
}

export interface Desktop {
  dark: boolean;
}

export const session = feed<Session>("session");
export const finished = feed<boolean>("finished");
export const desktop = feed<Desktop>("desktop");
