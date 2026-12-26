import type { Wallpaper } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { addLayer } from './layers.ts';
import { followPointer } from './pointer.ts';
import { changes, screens } from './screens.ts';
import { collection } from './sprites.ts';

export function wallpaper(context: ApiContext): Wallpaper {
  return {
    get surfaces() { return screens; },
    onSurfacesChanged(changed) {
      const listener = context.scope.guard(changed);
      changes.add(listener);
      return context.scope.disposable(() => changes.delete(listener));
    },
    addSprites: () => collection(context),
    followPointer: options => followPointer(context, options),
    addLayer: options => addLayer(context, options),
  };
}
