const MAXIMUM_SCALE = 0.95;
const SCALE_WEIGHT = 1;
const SPACE_WEIGHT = 0.1;

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Placed<W> extends Rect {
  window: W;
}

interface Row<W> {
  x: number;
  y: number;
  width: number;
  height: number;
  fullWidth: number;
  fullHeight: number;
  additionalScale: number;
  windows: Sized<W>[];
}

interface Sized<W> {
  window: W;
  box: Rect;
}

interface Layout<W> {
  rows: Row<W>[];
  maxColumns: number;
  gridWidth: number;
  gridHeight: number;
  scale: number;
}

const centerX = ({ box }: Sized<unknown>) => box.x + box.width / 2;
const centerY = ({ box }: Sized<unknown>) => box.y + box.height / 2;
const lerp = (from: number, to: number, progress: number) => from + (to - from) * progress;

function keepSameRow(row: Row<unknown>, width: number, idealWidth: number) {
  if (row.fullWidth + width <= idealWidth) return true;
  const oldRatio = row.fullWidth / idealWidth;
  const newRatio = (row.fullWidth + width) / idealWidth;
  return Math.abs(1 - newRatio) < Math.abs(1 - oldRatio);
}

function better(oldScale: number, oldSpace: number, scale: number, space: number) {
  const spacePower = (space - oldSpace) * SPACE_WEIGHT;
  const scalePower = (scale - oldScale) * SCALE_WEIGHT;
  if (scale > oldScale && space > oldSpace) return true;
  if (scale > oldScale) return scalePower > spacePower;
  if (space > oldSpace) return spacePower > scalePower;
  return false;
}

class Strategy<W> {
  constructor(
    private readonly screenHeight: number,
    private readonly spacing: number,
  ) {}

  weight({ box }: Sized<W>) {
    return lerp(1.5, 1, box.height / this.screenHeight);
  }

  layout(windows: Sized<W>[], numRows: number): Layout<W> {
    const totalWidth = windows.reduce((sum, window) => sum + window.box.width * this.weight(window), 0);
    const idealWidth = totalWidth / numRows;
    const sorted = windows.toSorted((a, b) => centerY(a) - centerY(b));
    const rows: Row<W>[] = [];
    let next = 0;
    for (let index = 0; index < numRows; index++) {
      const row: Row<W> = { x: 0, y: 0, width: 0, height: 0, fullWidth: 0, fullHeight: 0, additionalScale: 1, windows: [] };
      rows.push(row);
      for (; next < sorted.length; next++) {
        const window = sorted[next]!;
        const weight = this.weight(window);
        const width = window.box.width * weight;
        row.fullHeight = Math.max(row.fullHeight, window.box.height * weight);
        if (!keepSameRow(row, width, idealWidth) && index !== numRows - 1) break;
        row.windows.push(window);
        row.fullWidth += width;
      }
    }
    let gridHeight = 0;
    let widest = rows[0]!;
    for (const row of rows) {
      row.windows.sort((a, b) => centerX(a) - centerX(b));
      if (row.fullWidth > widest.fullWidth) widest = row;
      gridHeight += row.fullHeight;
    }
    return { rows, maxColumns: widest.windows.length, gridWidth: widest.fullWidth, gridHeight, scale: 0 };
  }

  scaleAndSpace(layout: Layout<W>, area: Rect): [number, number] {
    const horizontal = (layout.maxColumns - 1) * this.spacing;
    const vertical = (layout.rows.length - 1) * this.spacing;
    const scale = Math.min((area.width - horizontal) / layout.gridWidth, (area.height - vertical) / layout.gridHeight, MAXIMUM_SCALE);
    const space = ((layout.gridWidth * scale + horizontal) * (layout.gridHeight * scale + vertical)) / (area.width * area.height);
    layout.scale = scale;
    return [scale, space];
  }

  slots({ rows, scale }: Layout<W>, area: Rect): Placed<W>[] {
    for (const row of rows) {
      row.width = row.fullWidth * scale + (row.windows.length - 1) * this.spacing;
      row.height = row.fullHeight * scale;
    }
    const heightWithoutSpacing = rows.reduce((sum, row) => sum + row.height, 0);
    const verticalSpacing = (rows.length - 1) * this.spacing;
    const verticalScale = Math.min(1, (area.height - verticalSpacing) / heightWithoutSpacing);
    let compensation = 0;
    let y = 0;
    for (const row of rows) {
      const horizontalSpacing = (row.windows.length - 1) * this.spacing;
      const widthWithoutSpacing = row.width - horizontalSpacing;
      const horizontalScale = Math.min(1, (area.width - horizontalSpacing) / widthWithoutSpacing);
      if (horizontalScale < verticalScale) {
        row.additionalScale = horizontalScale;
        compensation += (verticalScale - horizontalScale) * row.height;
      } else {
        row.additionalScale = verticalScale;
      }
      row.x = area.x + Math.max(area.width - (widthWithoutSpacing * row.additionalScale + horizontalSpacing), 0) / 2;
      row.y = area.y + Math.max(area.height - (heightWithoutSpacing + verticalSpacing), 0) / 2 + y;
      y += row.height * row.additionalScale + this.spacing;
    }
    compensation /= 2;
    return rows.flatMap((row) => {
      const rowY = row.y + compensation;
      const rowHeight = row.height * row.additionalScale;
      let x = row.x;
      return row.windows.map((window) => {
        const cell = scale * this.weight(window) * row.additionalScale;
        const cellWidth = window.box.width * cell;
        const cellHeight = window.box.height * cell;
        const shown = Math.min(cell, MAXIMUM_SCALE);
        const width = window.box.width * shown;
        const height = window.box.height * shown;
        const placed = {
          window: window.window,
          x: Math.floor(x + (cellWidth - width) / 2),
          y: Math.floor(rows.length === 1 ? rowY + (rowHeight - height) / 2 : rowY + rowHeight - cellHeight),
          width,
          height,
        };
        x += cellWidth + this.spacing;
        return placed;
      });
    });
  }
}

export function arrange<W>(windows: Sized<W>[], area: Rect, screenHeight: number, spacing = 20): Placed<W>[] {
  if (windows.length === 0) return [];
  const strategy = new Strategy<W>(screenHeight, spacing);
  let best: Layout<W> | null = null;
  let lastColumns = -1;
  let lastScale = 0;
  let lastSpace = 0;
  for (let numRows = 1; ; numRows++) {
    const columns = Math.ceil(windows.length / numRows);
    if (columns === lastColumns) break;
    const layout = strategy.layout(windows, numRows);
    const [scale, space] = strategy.scaleAndSpace(layout, area);
    if (best && !better(lastScale, lastSpace, scale, space)) break;
    best = layout;
    lastColumns = columns;
    lastScale = scale;
    lastSpace = space;
  }
  return strategy.slots(best!, area);
}
