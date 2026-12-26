import type { Clipboard, Typing } from '@luft/extension-api';
import { confinedPath, reachableFolders } from '../../api/v1/core/confined.ts';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { after, cancel, command, request, sync } from '../../platform/native.ts';
import { closePanels } from './controls.ts';
import { register, state } from '../state.ts';

export function clipboard(context: ApiContext): Clipboard {
  function reachable(path: string) {
    if (!path.startsWith('/')) throw new Error('Expected a full path');
    return confinedPath(reachableFolders(context), path);
  }
  return {
    setText(text) { command('copy', 0, { text }); },
    setFiles(paths) { command('copy', 0, { files: paths.map(reachable) }); },
    setImage(path) {
      return request<void>('copy', { image: reachable(path), roots: reachableFolders(context) });
    },
  };
}

export function typing(context: ApiContext): Typing {
  let expiry = 0;
  let active: { dispose(): void } | undefined;
  context.scope.disposable(() => cancel(expiry));
  return {
    type(text) {
      if (!text || text.includes('\0') || !state().active || !state().canType || !context.gestures.recent) return false;
      closePanels();
      if (!sync<boolean>('insert', { insert: text })) return false;
      active ??= register(context, 'typing', () => ({ name: context.name }), context.openSettings);
      cancel(expiry);
      expiry = after(5000, () => { active?.dispose(); active = undefined; });
      return true;
    },
  };
}
