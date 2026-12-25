import type { Disposable, Helper, HelperProcess, Manifest } from '@luft/extension-api';

import { after, cancel } from '../../../platform/native.ts';
import { spawn } from '../../../platform/process.ts';
import { confinedPath } from './confined.ts';
import type { ApiContext } from './context.ts';

type HelperContext = Pick<ApiContext, 'path' | 'manifest' | 'scope' | 'helpers'>;

function listeners<Arg>(context: HelperContext, owned: Disposable[]) {
  const callbacks = new Set<(arg: Arg) => void>();
  return {
    emit: (arg: Arg) => callbacks.forEach(callback => callback(arg)),
    add: (callback: (arg: Arg) => void): Disposable => {
      const guarded = context.scope.guard(callback);
      callbacks.add(guarded);
      const listening = context.scope.disposable(() => callbacks.delete(guarded));
      owned.push(listening);
      return listening;
    },
  };
}

const command = (folder: string, { helper }: Manifest, args: string[]) => ({
  argv: [confinedPath([folder], helper!.path), ...args], cwd: folder, env: { LUFT_EXTENSION_DIR: folder },
});

function start(context: HelperContext, args: string[]): HelperProcess {
  const owned: Disposable[] = [];
  const lines = listeners<string>(context, owned);
  const exits = listeners<number>(context, owned);
  let alive = true;
  const process = spawn({
    ...command(context.path, context.manifest, args),
    onLine: line => {
      if (alive) lines.emit(line);
    },
    onExit: code => {
      if (!alive) return;
      alive = false;
      exits.emit(code ?? 1);
      stop.dispose();
    },
  });
  context.helpers.add(process);
  const stop = context.scope.disposable(() => {
    context.helpers.delete(process);
    if (alive) process.stop();
    alive = false;
    for (const listening of owned.splice(0)) listening.dispose();
  });
  return {
    get running() {
      return alive;
    },
    write: line => {
      process.write(line);
      return Promise.resolve();
    },
    onLine: received => lines.add(received),
    onExit: exited => exits.add(exited),
    close: () => process.closeInput(),
    dispose: () => stop.dispose(),
  };
}

const LONGEST_UNDOING = 10000;

/** Resolves once the helper has ended, or after ten seconds. */
export function awaitHelper(run: (ended: () => void) => void): Promise<void> {
  return new Promise(resolve => {
    const limit = after(LONGEST_UNDOING, resolve);
    run(() => {
      cancel(limit);
      resolve();
    });
  });
}

export async function runTurnedOffHelper(path: string, manifest: Manifest): Promise<void> {
  const turnedOff = manifest.helper?.turnedOff;
  if (turnedOff) await awaitHelper(ended => spawn({ ...command(path, manifest, turnedOff), onExit: ended }));
}

export function helperApi(context: HelperContext): Helper {
  return { start: (args = []) => start(context, args) };
}
