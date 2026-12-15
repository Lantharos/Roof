type Point = [number, number];

const CENTER: Point = [24, 26];
const SQUASH = 1.15;
const ARC_STEPS = 40;
const VIEW = "3 1.5 42 42";

function arc(rx: number, from: Point | null, to: Point | null): Point[] {
  const angle = ([x, y]: Point) => (Math.atan2((y - CENTER[1]) / SQUASH, x - CENTER[0]) + 2 * Math.PI) % (2 * Math.PI);
  const start = from ? angle(from) : Math.PI;
  let end = to ? angle(to) : 2 * Math.PI;
  while (end <= start) end += 2 * Math.PI;
  return Array.from({ length: ARC_STEPS + 1 }, (_, index) => {
    const theta = start + ((end - start) * index) / ARC_STEPS;
    return [CENTER[0] + rx * Math.cos(theta), CENTER[1] + rx * SQUASH * Math.sin(theta)];
  });
}

const RIDGES: Point[][][] = [
  [[[21, 32.5], ...arc(3, null, null), [27, 30]]],
  [[[17, 38.5], ...arc(7, null, null), [31, 35]]],
  [[[13, 34], ...arc(11, null, [17.69, 15.64])], [...arc(11, [20.24, 14.11], null), [35, 41]]],
  [[[9, 31], ...arc(15, null, null), [39, 37.5]]],
  [arc(19, [6.78, 16.77], [41.22, 16.77])],
];
const CHECK: Point[] = [[15, 24.5], [21.5, 31], [33.5, 18.5]];

const line = (points: Point[]) => "M" + points.map(([x, y]) => `${x.toFixed(2)} ${y.toFixed(2)}`).join("L");

function drawing(paths: Point[][], stroke: number): string {
  const d = paths.map(line).join("");
  return `<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="${VIEW}"><path d="${d}" fill="none" stroke="#fff" stroke-width="${stroke}" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
}

/** The reader's ridges, innermost first, each drawn on its own so they can light up in turn. */
export const ridges = RIDGES.map((paths) => drawing(paths, 2.2));
export const check = drawing([CHECK], 2.6);
