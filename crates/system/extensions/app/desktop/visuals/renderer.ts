import { command } from '../../platform/native.ts';

export const send = (batch: object) => command('visual', 0, batch);

/** The pictures the shell holds for sprites and layers, by the number it knows them by. */
export const sheets = new Map<number, string>();

let last = 0;
export const nextId = () => ++last;

export function loadSheet(file: string) {
  const id = nextId();
  sheets.set(id, file);
  send({ sheets: [[id, file]] });
  return id;
}

export function forgetSheets(ids: number[]) {
  for (const id of ids) sheets.delete(id);
  send({ forget: ids });
}
