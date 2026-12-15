const MARGIN = 56;
const LARGE_MARGIN = 88;
const LARGE_DISPLAY = 1300;
const CLOCK_SHARE = 0.3;
const CLOCK_SIZE = 0.6;
const SMALLEST_CLOCK = 40;
const DATE_HEIGHT = 27;
const DATE_GAP = 22;
const INK_TOP = 0.234;
const LINE = 1.21;

export interface Layout {
  margin: number;
  dateTop: number;
  clockTop: number;
  clockSize: number;
  clockOrigin: number;
}

export function layoutFor(height: number): Layout {
  const margin = height >= LARGE_DISPLAY ? LARGE_MARGIN : MARGIN;
  const clockSize = Math.max(SMALLEST_CLOCK, Math.round((height - 2 * margin) * CLOCK_SHARE * CLOCK_SIZE));
  const inkTop = margin + DATE_HEIGHT + DATE_GAP;
  return {
    margin,
    dateTop: margin,
    clockTop: Math.round(inkTop - clockSize * INK_TOP),
    clockSize,
    clockOrigin: INK_TOP / LINE,
  };
}
