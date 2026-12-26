import type { ApiContext } from '../../api/v1/core/context.ts';
import { animate, forgetProgram, frames, tryProgram, type Step } from './frames.ts';
import { nextId, send } from './renderer.ts';
import { changes, screens } from './screens.ts';

interface Program { owner: string; compiled(error?: string): void; reconnect(): void }

export const programs = new Map<number, Program>();
export const slowPrograms = new Map<number, () => void>();
const effects = new Set<() => void>();
let resting = false;

export function rest(idle: boolean) {
  if (resting === idle) return;
  resting = idle;
  for (const repaint of effects) repaint();
}

export function graphicsProgram(context: ApiContext, source: string, ready: (error?: string) => void, slow: () => void, warp?: 'Screen' | { Desktop: [number, number][] }) {
  const id = nextId();
  const reconnect = () => send({ program: [id, source], warp });
  programs.set(id, { owner: context.manifest.id, reconnect, compiled: context.scope.guard(ready) });
  slowPrograms.set(id, context.scope.guard(slow));
  reconnect();
  return {
    id,
    draw(parts: object[], previous?: number) {
      if (parts.length) tryProgram(id, source);
      const layers = [[id, parts]];
      if (previous !== undefined) layers.push([previous, []]);
      send({ layers });
    },
    dispose() { slowPrograms.delete(id); programs.delete(id); forgetProgram(id); send({ unload: [id] }); },
  };
}

export function graphicUpdates(repaint: Step) {
  const repaintOnce = () => animate(repaint);
  changes.add(repaintOnce);
  effects.add(repaintOnce);
  return {
    repaintOnce,
    pause() { frames.delete(repaint); },
    dispose() { effects.delete(repaintOnce); changes.delete(repaintOnce); frames.delete(repaint); },
    get resting() { return resting; },
    get screens() { return screens; },
  };
}
