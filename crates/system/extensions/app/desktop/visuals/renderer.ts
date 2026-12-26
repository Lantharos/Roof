import { command } from '../../platform/native.ts';

export const send = (batch: object) => command('visual', 0, batch);

/** The pictures the shell holds for sprites and layers, by the number it knows them by. */
export const sheets = new Map<number, string>();

let last = 0;
export const nextId = () => ++last;
