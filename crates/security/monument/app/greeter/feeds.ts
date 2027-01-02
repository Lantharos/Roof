import { feed } from "@lantharos/adler/shell";

export interface Person {
  user: string;
  name: string;
  uid: number;
  icon: string | null;
  session: string;
  language: string;
  ways: string[];
  method: string | null;
}

export interface Session {
  id: string;
  name: string;
  command: string[];
  environment: string[];
}

export interface Greeter {
  people: Person[];
  chosen: string | null;
  others: boolean;
  sessions: Session[];
  defaultSession: string | null;
  language: string | null;
}

export interface Scans {
  result: string | null;
  read: number;
  lidClosed: boolean;
}

export const greeter = feed<Greeter>("greeter");
export const ways = feed<{ uid: number; ways: string[] }>("ways");
export const typed = feed<{ user: string; person: Person | null }>("typed");
export const remembered = feed<{ user: string }>("remembered");
export const scans = feed<Scans>("scans");
export const wake = feed<number>("wake");
/** The wallpapers of whoever is shown, once the login screen wears their look. */
export const dressed = feed<{ wallpapers: string[] }>("dressed");
