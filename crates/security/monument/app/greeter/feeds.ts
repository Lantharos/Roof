import { feed } from "@lantharos/adler";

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
  defaultSession: string;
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
export const remembered = feed<string>("remembered");
export const signIn = feed<{ kind: string }>("sign-in");
export const scans = feed<Scans>("scans");
export const wake = feed<boolean>("wake");
