const PURPOSES: Record<number, string> = {
  2: "digits",
  3: "number",
  4: "phone",
  5: "url",
  6: "email",
  9: "digits",
  13: "terminal",
};

const EMOJI_PURPOSES = new Set([0, 1, 8, 13]);

export const Hint = {
  autoCapitalization: 4,
  lowercase: 8,
  uppercase: 16,
  titlecase: 32,
} as const;

export function purposeName(purpose: number): string {
  return PURPOSES[purpose] ?? "normal";
}

export function offersEmoji(purpose: number): boolean {
  return EMOJI_PURPOSES.has(purpose);
}

export function levelFromHints(hints: number, before: string, hasShift: boolean): "default" | "shift" | null {
  if (hints & Hint.lowercase) return "default";
  if (!hasShift) return null;
  if (hints & Hint.uppercase) return "shift";
  if (hints & Hint.titlecase) return before === "" || before.endsWith(" ") ? "shift" : "default";
  if (hints & Hint.autoCapitalization) {
    const trimmed = before.trimEnd();
    return trimmed === "" || /[.!?]$/.test(trimmed) ? "shift" : "default";
  }
  return null;
}
