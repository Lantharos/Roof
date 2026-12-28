export const UNIT = 168;

const MARGIN = 16;
const GAP = 16;

/** How long a widget is that spans `cells` of the grid. */
export const spanned = (cells: number) => cells * (UNIT + GAP) - GAP;

/** One direction of a screen's grid, which keeps to both edges and leaves what room is spare in the middle. */
export class Lane {
  readonly cells: number;

  constructor(private readonly start: number, private readonly length: number) {
    this.cells = Math.max(1, Math.floor((length - 2 * MARGIN + GAP) / (UNIT + GAP)));
  }

  /** Where a widget spanning `cells` starts, measured from the edge it's nearer to. */
  at(cell: number, cells: number) {
    if (2 * cell + cells <= this.cells) return this.start + MARGIN + cell * (UNIT + GAP);
    return this.start + this.length - MARGIN - spanned(this.cells - cell);
  }
}
