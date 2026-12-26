import type { Disposable, Sprite, SpriteOptions, SpritePlace, Sprites, SpriteSheet } from '@luft/extension-api';
import { confinedPath, reachableFolders } from '../../api/v1/core/confined.ts';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { command, sync } from '../../platform/native.ts';
import { animate, frames, placed, schedule } from './frames.ts';
import { handlers, sprites, type Input } from './pointer.ts';
import { nextId, send, sheets } from './renderer.ts';
import { changes, screens } from './screens.ts';

export function collection(context: ApiContext): Sprites {
  let lifted = false;
  const loaded = new Map<SpriteSheet, number>();
  const children = new Set<Disposable>();
  function own(dispose: () => void) {
    const handle = { dispose() { if (children.delete(handle)) dispose(); } };
    children.add(handle);
    return handle;
  }
  function add(options: SpriteOptions): Sprite {
    const { sheet, height, pivot = [0.5, 1] } = options;
    const source = loaded.get(sheet);
    if (!source) throw new Error('Unknown sprite sheet');
    const id = nextId();
    let description = '';
    let announced = '';
    function describe() {
      const value = placed.has(id) ? description : '';
      if (value === announced) return;
      announced = value;
      command('describe', 0, [id, value]);
    }
    const handle = own(() => { placed.delete(id); describe(); sprites.delete(id); handlers.delete(id); changes.delete(reposition); schedule(id); });
    let last: SpritePlace | undefined;
    const sprite: Sprite = {
      ...handle,
      describe(label) { description = label; describe(); },
      sizeOn(display) {
        const scale = screens.find(s => s.index === display)!.scale;
        return options.smooth ? height : Math.max(1, Math.round(height * scale / sheet.cell)) * sheet.cell / scale;
      },
      place(place) {
        if (!children.has(handle)) return;
        last = place;
        const { x, y, frame, flipped } = place;
        const { opacity = 1, scaleX = 1, scaleY = 1, rotation = 0 } = options.smooth ? place : {};
        const on = options.smooth ? undefined : place.on;
        const display = options.smooth ? options.display ?? screens.find(screen => screen.primary)?.index : place.display;
        const screen = screens.find(screen => screen.index === display);
        if (!screen || display === undefined) {
          if (placed.delete(id)) { describe(); schedule(id); }
          return;
        }
        const size = sprite.sizeOn(display);
        const w = size * scaleX, h = size * scaleY;
        const window = on ? screen.windows.find(w => w.id === on) : undefined;
        if (on && !window) {
          if (placed.delete(id)) { describe(); schedule(id); }
          return;
        }
        const { columns, rows } = sheet;
        const angle = rotation * Math.PI / 180;
        const c = Math.cos(angle), s = Math.sin(angle);
        const dx = (0.5 - pivot[0]) * w, dy = (0.5 - pivot[1]) * h;
        const rect = [x + (window?.x ?? 0) + dx * c - dy * s - w / 2, y + (window?.y ?? 0) + dy * c + dx * s - h / 2, w, h];
        if (!options.smooth) {
          rect[0] = Math.round(rect[0]! * screen.scale) / screen.scale;
          rect[1] = Math.round(rect[1]! * screen.scale) / screen.scale;
        }
        const uv = [(frame % columns + Number(!!flipped)) / columns, Math.floor(frame / columns) / rows, (flipped ? -1 : 1) / columns, 1 / rows];
        const current = placed.get(id);
        const smooth = !!options.smooth;
        if (current && current.target === on && current.display === display && current.opacity === opacity &&
          current.spin[0] === c && current.spin[1] === s && rect.every((n, i) => current.rect[i] === n) &&
          uv.every((n, i) => current.uv[i] === n)) return;
        placed.set(id, { id, target: on, sheet: source, display, rect, uv, opacity, lifted: smooth && lifted, smooth,
          spin: [c, s], pressable: smooth ? !!options.pressable : !!(options.onClick || options.onPicked) });
        describe();
        schedule(id);
      },
    };
    sprites.set(id, sprite);
    const reposition = () => { if (last) sprite.place(last); };
    changes.add(reposition);
    let down: Input | undefined;
    let carried = false;
    handlers.set(id, { owner: context, input: context.scope.guard(event => {
      if (options.smooth || !last) return;
      if (event.phase === 'down') { down = event; return; }
      if (!down || event.id !== down.id) return;
      if (event.phase === 'gone') { down = undefined; carried = false; return; }
      if (!carried && options.onPicked && Math.hypot(event.x - down.x, event.y - down.y) > 5) {
        carried = true;
        options.onPicked();
      }
      if (carried) {
        const point = { display: event.display, x: event.x, y: event.y + sprite.sizeOn(event.display) / 2 };
        sprite.place({ ...last, ...point, on: undefined });
        placed.get(id)!.lifted = event.phase !== 'up';
        schedule(id);
        if (event.phase === 'up') options.onDropped?.(point);
        else options.onCarried?.(point);
      } else if (event.phase === 'up' && options.onClick) context.fromPerson(options.onClick)();
      if (event.phase === 'up') { down = undefined; carried = false; }
    }) });
    return sprite;
  }
  return {
    ...context.scope.disposable(() => {
      for (const child of children) child.dispose();
      send({ forget: [...loaded.values()] });
      for (const id of loaded.values()) sheets.delete(id);
      loaded.clear();
    }),
    loadSheet({ path, cell }) {
      const file = confinedPath(reachableFolders(context), path);
      const [width, height] = sync<[number, number]>('sheetSize', file);
      if (!Number.isInteger(cell) || cell <= 0 || width % cell || height % cell || !width || !height || width * height > 8388608) throw new Error('Invalid sprite dimensions');
      const sheet = { columns: width / cell, rows: height / cell, cell };
      const id = nextId();
      loaded.set(sheet, id);
      sheets.set(id, file);
      send({ sheets: [[id, file]] });
      return sheet;
    },
    add,
    lift(value) {
      lifted = value;
      for (const graphic of placed.values()) if (graphic.smooth && [...loaded.values()].includes(graphic.sheet)) {
        graphic.lifted = lifted;
        schedule(graphic.id);
      }
    },
    onFrame(step) {
      let last: number | undefined;
      const callback = (time: number) => {
        const elapsed = last === undefined ? 0 : time - last;
        last = time;
        if (!context.scope.run(() => step(elapsed))) handle.dispose();
      };
      const handle = own(() => frames.delete(callback));
      animate(callback);
      return handle;
    },
  };
}
