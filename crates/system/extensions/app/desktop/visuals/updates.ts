import type { SurfaceDisplay } from '@luft/extension-api';
import { stream } from '../../platform/native.ts';
import { placedPopup, type Placement } from '../controls/popup-position.ts';
import { advance, drawAgain, forgetDrawn } from './frames.ts';
import { pointed, regions, type Input } from './pointer.ts';
import { programs, rest, slowPrograms } from './programs.ts';
import { send, sheets } from './renderer.ts';
import { layOut, listening } from './screens.ts';

interface Update { slow?: number; resting?: boolean; popup?: Placement; program?: number; error?: string; connected?: boolean; screens?: SurfaceDisplay[]; time?: number; pointer?: Input }

const crashListeners = new Set<(owners: string[]) => void>();
let connections = 0;

export function onDesktopCrash(listener: (owners: string[]) => void) {
  crashListeners.add(listener);
}

function connect() {
  forgetDrawn();
  if (connections++) {
    const owners = [...new Set(Array.from(programs.values(), program => program.owner))];
    for (const crashed of crashListeners) crashed(owners);
  }
  regions();
  for (const layer of programs.values()) layer.reconnect();
  send({ listen: listening(), sheets: [...sheets] });
  drawAgain();
}

function update({ resting, slow, popup, program, error, connected, screens, time, pointer }: Update) {
  if (slow) slowPrograms.get(slow)?.();
  if (resting !== undefined) rest(resting);
  if (popup) placedPopup(popup);
  if (program) programs.get(program)?.compiled(error);
  if (connected) connect();
  if (screens) layOut(screens);
  if (time !== undefined) advance(time);
  if (pointer) pointed(pointer);
}

stream('graphics', null, value => update(value as Update));
