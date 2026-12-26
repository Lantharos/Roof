export const PLACES = ["top-start", "top-center", "top-end", "middle-start", "middle-center", "bottom-start", "bottom-center"] as const;
export const PARTS = ["clock", "widgets", "signIn"] as const;

export type Place = (typeof PLACES)[number];
export type Part = (typeof PARTS)[number];
export type Places = Readonly<Record<Part, Place>>;
