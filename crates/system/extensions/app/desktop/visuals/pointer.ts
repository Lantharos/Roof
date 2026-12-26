import type { DesktopPointerEvent, PointerFollow, PointerFollowOptions, Sprite } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { send } from './renderer.ts';

export interface Input extends Omit<DesktopPointerEvent, 'sprite'> { sprite: number }
type Follow = PointerFollowOptions & { inside: Set<number>; owner: ApiContext };

const pointers = new Set<Follow>();
export const handlers = new Map<number, { owner: ApiContext; input(event: Input): void }>();
export const sprites = new Map<number, Sprite>();

export const regions = () => send({ areas: [...pointers].flatMap(p => p.areas) });

export function followPointer(context: ApiContext, options: PointerFollowOptions): PointerFollow {
  const follow = { ...options, owner: context, inside: new Set<number>(), onPointer: context.scope.guard(options.onPointer) };
  pointers.add(follow);
  regions();
  return { ...context.scope.disposable(() => { pointers.delete(follow); regions(); }), setAreas(areas) { follow.areas = areas; regions(); } };
}

export function pointed(pointer: Input) {
  const handler = handlers.get(pointer.sprite);
  handler?.input(pointer);
  for (const follow of pointers) {
    const own = handler?.owner === follow.owner;
    const inside = pointer.phase !== 'gone' && (own || !handler && follow.areas.some(a => a.display === pointer.display &&
      pointer.x >= a.x && pointer.y >= a.y && pointer.x < a.x + a.width && pointer.y < a.y + a.height));
    if (inside) {
      follow.inside.add(pointer.id);
      follow.onPointer({ ...pointer, sprite: own ? sprites.get(pointer.sprite)! : null });
      if (pointer.kind === 'touch' && pointer.phase === 'up') follow.inside.delete(pointer.id);
    } else if (follow.inside.delete(pointer.id)) follow.onPointer({ ...pointer, phase: 'gone', sprite: null });
  }
}
