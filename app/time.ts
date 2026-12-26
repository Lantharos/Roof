export const DIAL_SIZE = 132;

const TICKS = Array.from({ length: 60 }, (_, i) =>
  '<path transform="rotate(' + (6 * i) + ')" d="M0 -60v' + (i % 5 === 0 ? 8 : 3) + '" opacity="' + (i % 5 ? 0.4 : 1) + '"/>').join("");

const face = (hands: string) =>
  '<svg xmlns="http://www.w3.org/2000/svg" width="' + DIAL_SIZE + '" height="' + DIAL_SIZE + '"><g transform="translate(66 66)" stroke="white" stroke-width="2" stroke-linecap="round">'
  + TICKS + hands + '</g></svg>';

export const DIAL_FACE = face("");

export function dial(now: Date, seconds: boolean) {
  const hand = (angle: number, length: number, width: number) =>
    '<path d="M0 4V-' + length + '" transform="rotate(' + angle + ')" stroke-width="' + width + '"/>';
  return face(hand((now.getHours() + now.getMinutes() / 60) * 30, 30, 6) + hand(now.getMinutes() * 6, 46, 4)
    + (seconds ? hand(now.getSeconds() * 6, 54, 1.5) : ""));
}

export function lunarPhase(now: Date) {
  return ((now.getTime() - Date.UTC(2000, 0, 6, 18, 14)) / 86_400_000 / 29.530588853) % 1;
}

export function moonGlyph(phase: number) {
  return ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"][Math.round(phase * 8) % 8];
}
