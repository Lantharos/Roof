import { confinedPath } from '../../api/v1/core/confined.ts';
import type { ApiContext } from '../../api/v1/core/context.ts';

export function resolveIcon(context: ApiContext, name: string) {
  return name.includes('/') || name.endsWith('.svg') ? confinedPath([context.path], name) : name.replace(/-symbolic$/, '');
}
