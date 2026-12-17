export const CLOCK_FACES = ["monument", "centered", "stacked", "serif", "heavy", "thin"] as const;
export const PLACES = ["top-start", "top-center", "top-end", "middle-start", "middle-center", "bottom-start", "bottom-center"] as const;
export const PARTS = ["clock", "widgets", "signIn"] as const;

export type ClockFace = (typeof CLOCK_FACES)[number];
export type Place = (typeof PLACES)[number];
export type Part = (typeof PARTS)[number];
export type Places = Readonly<Record<Part, Place>>;

export interface LockLook {
  transition: "fade" | "slide";
  picture: string | null;
  clock: ClockFace;
  clockColor: string;
  clockSize: number;
  date: "above" | "below";
  material: string;
  places: Places;
  widgets: string[];
}

const SHARES = { top: 0, middle: 0.5, bottom: 1, start: 0, center: 0.5, end: 1 } as const;
const ALIGNMENTS = ["start", "center", "end"] as const;

export function shares(place: Place): [across: number, down: number] {
  const [row, column] = place.split("-") as [keyof typeof SHARES, keyof typeof SHARES];
  return [SHARES[column], SHARES[row]];
}

export const alignment = (place: Place): (typeof ALIGNMENTS)[number] => ALIGNMENTS[shares(place)[0] * 2]!;
