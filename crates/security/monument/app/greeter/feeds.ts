import { feed } from "@lantharos/adler";

export interface Person {
  user: string;
  name: string;
  uid: number;
  icon: string | null;
  session: string;
  language: string;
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

export const greeter = feed<Greeter>("greeter");
export const remembered = feed<string>("remembered");
export const signIn = feed<{ kind: string }>("sign-in");
export const fingerprintState = feed<{ started: boolean }>("fingerprint");
export const wake = feed<boolean>("wake");
