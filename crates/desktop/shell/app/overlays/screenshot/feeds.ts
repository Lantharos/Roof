import { feed } from "@lantharos/adler";

export interface Picture {
  plain: string;
  pointer: string | null;
  width: number;
  height: number;
}

export interface Pictures {
  serial: number;
  pictures: Record<string, Picture>;
}

export interface Taken {
  clip: string;
}

export const outputPictures = feed<Pictures>("screenshot-outputs");
export const windowPictures = feed<Pictures>("screenshot-windows");
export const taken = feed<Taken>("screenshot-taken");
export const refused = feed<number>("screenshot-refused");
export const recordingNow = feed<boolean>("screenshot-recording");
