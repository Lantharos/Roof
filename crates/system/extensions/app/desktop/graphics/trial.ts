import { writeKey } from '../../platform/dconf.ts';
import { join, kindOf, makeFolder, parent, removeTree, writeNow } from '../../platform/files.ts';
import { stateDir } from '../../platform/system.ts';

export const offKey = '/com/lantharos/luft/screen-effects-off';

const note = join(stateDir, 'roof', 'screen-effects-starting');
let interrupted = kindOf(note) === 'file';

export const wasInterrupted = () => interrupted;

export async function stayOff(): Promise<void> {
  await writeKey(offKey, true);
  interrupted = false;
  removeTree(note);
}

export function startTrial(): void {
  makeFolder(parent(note));
  writeNow(note, '');
}

export function finishTrial(): void {
  removeTree(note);
}
