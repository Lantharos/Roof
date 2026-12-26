import type { Point, Rect } from '@luft/extension-api';
import { command } from '../../platform/native.ts';

export interface Placement extends Point { display: string; id: number; work: Rect }
const waiting = new Map<number, (location: Placement) => void>();
let next = 0;

export function placePopup(point: Point | null, ready: (location: Placement) => void) {
  const id = ++next;
  waiting.set(id, ready);
  command('visual', 0, { popup: [id, point && [point.x, point.y]] });
  return () => waiting.delete(id);
}

export function placedPopup(location: Placement) {
  waiting.get(location.id)?.(location);
  waiting.delete(location.id);
}
