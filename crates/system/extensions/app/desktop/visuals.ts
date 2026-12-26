import { placedPopup, type Placement } from "./popup-position.ts";
import { observe, state, watch } from './state.ts';
import type { Layer, LayerOptions, Rect } from '@luft/extension-api';
import { samplers, shader } from './graphics/shader.ts';
import type { DesktopPointerEvent, Disposable, EffectWindow, PointerFollowOptions, Sprite, SpriteOptions, SpritePlace, SpriteSheet, Sprites, SurfaceDisplay, Wallpaper } from '@luft/extension-api';
import { confinedPath, reachableFolders } from '../api/v1/core/confined.ts';
import type { ApiContext } from '../api/v1/core/context.ts';
import { watchDconf } from '../platform/dconf.ts';
import { motionEnabled } from './appearance.ts';
import { notifications } from './notices.ts';
import { after, cancel, command, stream, sync } from '../platform/native.ts';
import { finishTrial, startTrial } from './graphics/trial.ts';

interface Graphic {
  id: number;
  sheet: number;
  display: number;
  rect: number[];
  uv: number[];
  opacity: number;
  lifted: boolean;
  target?: string;
  spin: number[];
  pressable: boolean;
  smooth: boolean;
}

interface Input extends Omit<DesktopPointerEvent, 'sprite'> { sprite: number }
interface Update { slow?: number; resting?: boolean; popup?: Placement; program?: number; error?: string;  connected?: boolean; screens?: SurfaceDisplay[]; time?: number; pointer?: Input }
const send = (batch: object) => command('visual', 0, batch);
const changes = new Set<() => void>();
type Step = (time: number) => number | void;
const frames = new Map<Step, number>();
const WAKE_AHEAD_MS = 5;
const PROVEN_AFTER = 2;
type Follow = PointerFollowOptions & { inside: Set<number>; owner: ApiContext };
const pointers = new Set<Follow>();
const handlers = new Map<number, { owner: ApiContext; input(event: Input): void }>();
const regions = () => send({ areas: [...pointers].flatMap(p => p.areas) });
const placed = new Map<number, Graphic>();
const sprites = new Map<number, Sprite>();
const sheets = new Map<number, string>();
const dirty = new Set<number>();
let screens: SurfaceDisplay[] = [];
let resting = false;
const effects = new Set<() => void>();
const slowPrograms = new Map<number, () => void>();
const tried = new Map<number, string>();
const proven = new Set<string>();
const crashListeners = new Set<(owners: string[]) => void>();
let connections = 0;
let unproven = 0;
let next = 0;
let scheduled = 0;
let pending = false;
let wanted = false;
let alarm = 0;
let subscribers = 0;
let ready = Promise.withResolvers<void>();

export function graphics(scope: ApiContext['scope']) {
  if (++subscribers === 1) send({ listen: true });
  scope.disposable(() => {
    if (--subscribers) return;
    send({ listen: false });
    screens = [];
    ready.resolve();
    ready = Promise.withResolvers<void>();
  });
  return ready.promise;
}

function paint() {
  scheduled = 0;
  const frame = wanted && !pending;
  wanted = false;
  const sprites: Graphic[] = [];
  const remove: number[] = [];
  for (const id of dirty) {
    const current = placed.get(id);
    if (current) sprites.push(current);
    else remove.push(id);
  }
  dirty.clear();
  if (frame || sprites.length || remove.length) send({ frame, sprites, remove });
  pending ||= frame;
}

function schedule(id?: number) {
  if (id !== undefined) dirty.add(id);
  scheduled ||= after(0, paint);
}

function requestFrame() {
  cancel(alarm);
  wanted = true;
  schedule();
}

function animate(step: Step) {
  frames.set(step, 0);
  requestFrame();
}

function waitForNext(time: number) {
  if (unproven) return requestFrame();
  if (!frames.size) return;
  const wait = (Math.min(...frames.values()) - time) * 1000 - WAKE_AHEAD_MS;
  if (wait > 0) alarm = after(wait, requestFrame);
  else requestFrame();
}

function advance(time: number) {
  pending = false;
  cancel(alarm);
  if (unproven && !--unproven) {
    for (const source of tried.values()) proven.add(source);
    finishTrial();
  }
  for (const [step, due] of [...frames]) {
    if (due > time + 0.0005 || !frames.has(step)) continue;
    frames.set(step, Infinity);
    const next = step(time) ?? 0;
    if (frames.get(step) === Infinity) frames.set(step, next);
  }
  waitForNext(time);
}

function tryProgram(id: number, source: string) {
  if (tried.has(id)) return;
  tried.set(id, source);
  if (proven.has(source)) return;
  if (!unproven) startTrial();
  unproven = PROVEN_AFTER;
  requestFrame();
}

function forgetProgram(id: number) {
  tried.delete(id);
  if (tried.size || !unproven) return;
  unproven = 0;
  finishTrial();
}

export function onDesktopCrash(listener: (owners: string[]) => void) {
  crashListeners.add(listener);
}

const appIds = new Map<string, string | null>();
let appsKnown = 0;
/** Kestrel names windows as their apps do, which isn't always how their desktop files do. */
function nameApps() {
  if (appsKnown !== state()?.apps.length) {
    appsKnown = state()?.apps.length ?? 0;
    appIds.clear();
  }
  for (const screen of screens) for (const window of screen.windows) {
    const { info } = window as typeof window & { info: EffectWindow };
    const raw = info.appId;
    if (!raw) continue;
    let id = appIds.get(raw);
    if (id === undefined) appIds.set(raw, id = sync<string | null>('appId', raw));
    info.appId = id;
  }
}

let lastTaskbar = '';
function taskbars() {
  if (!state()) return;
  lastTaskbar = JSON.stringify(state().taskbar);
  screens = screens.map(screen => ({ ...screen, taskbar: state().taskbar.filter(part => part.output === screen.id) }));
}
watch(['taskbar'], () => {
  if (!screens.length || JSON.stringify(state().taskbar) === lastTaskbar) return;
  taskbars();
  for (const change of [...changes]) change();
});

function update({ resting: idle, slow, popup, program, error, connected, screens: layout, time, pointer }: Update) {
  if (slow) slowPrograms.get(slow)?.();
  if (idle !== undefined && resting !== idle) {
    resting = idle;
    for (const repaint of effects) repaint();
  }
  if (popup) placedPopup(popup);
  if (program) programs.get(program)?.compiled(error);
  if (connected) {
    pending = false;
    tried.clear();
    proven.clear();
    if (connections++) {
      const owners = [...new Set(Array.from(programs.values(), program => program.owner))];
      for (const crashed of crashListeners) crashed(owners);
    }
    regions();
    for (const layer of programs.values()) layer.reconnect();
    send({ listen: subscribers > 0, sheets: [...sheets] });
    for (const id of placed.keys()) schedule(id);
    if (frames.size || unproven) requestFrame();
  }
  if (subscribers && layout?.length) {
    screens = layout;
    nameApps();
    taskbars();
    ready.resolve();
    for (const change of [...changes]) change();
  }
  if (time !== undefined) advance(time);
  if (pointer) {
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
}

stream('graphics', null, value => update(value as Update));

function collection(context: ApiContext): Sprites {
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
    const id = ++next;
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
      const id = ++next;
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

export function wallpaper(context: ApiContext): Wallpaper {
  return {
    get surfaces() { return screens; },
    onSurfacesChanged(changed) {
      const listener = context.scope.guard(changed);
      changes.add(listener);
      return context.scope.disposable(() => changes.delete(listener));
    },
    addSprites: () => collection(context),
    followPointer(options) {
      const follow = { ...options, owner: context, inside: new Set<number>(), onPointer: context.scope.guard(options.onPointer) };
      pointers.add(follow);
      regions();
      return { ...context.scope.disposable(() => { pointers.delete(follow); regions(); }), setAreas(areas) { follow.areas = areas; regions(); } };
    },
    addLayer: options => addLayer(context, options),
  };
}

const programs = new Map<number, { owner: string; compiled(error?: string): void; reconnect(): void }>();

function addLayer(context: ApiContext, options: LayerOptions): Layer {
  const id = ++next;
  let active = false;
  let compiled = false;
  let requested = false;
  let slow = false;
  let previous: number | undefined;
  let started: number | undefined;
  const above = options.depth !== 'below-windows';
  type Atlas = { file: string; pictures: number[]; count: number; grid: [number,number]; id: number; name: string };
  const atlases = new Map<string, Atlas>();
  function forget(name: string) {
    const atlas = atlases.get(name);
    if (!atlas) return;
    sheets.delete(atlas.id);
    send({ forget: [atlas.id] });
    command('dropAtlas', atlas.id);
    atlases.delete(name);
  }
  const names = options.atlases ?? [];
  const texture = names.length ? 'layout(set=0,binding=1) uniform sampler roof_sampler;\n' : '';
  const fields = names.map(name => `uniform vec2 ${name}_grid; uniform float ${name}_count; uniform vec4 ${name}_pictures[8];`).join('\n');
  const declarations = samplers(names) + (options.declarations ?? '');
  const throughBar = !above && options.throughTaskbar;
  const mask = throughBar ? 'uniform vec4 roof_bar; uniform float roof_radius;\n' : '';
  const clip = throughBar ? 'if (roof_bar.z > 0.0) layer_color *= 1.0 - smoothstep(-0.5, 0.5, outline_distance(gl_FragCoord.xy, roof_bar, vec4(roof_radius)));\n' : '';
  const program = shader(mask + 'uniform vec2 layer_size;\nuniform vec4 layer_area;\n' + texture + fields + '\n' + declarations,
    'vec2 layer_position = layer_area.xy + roof_uv * layer_area.zw;\nvec4 layer_color = vec4(0.0);\n{\n' + options.shader + '\n}\n' + clip + 'roof_out = layer_color;');
  function reshape() {
    return screens.filter(s => !s.fullscreen).flatMap(screen => {
      const { index, primary, width, height, windows } = screen;
      const area = options.area ? options.area(screen) : { x: 0, y: 0, width, height };
      const areas: readonly Rect[] = !area ? [] : Array.isArray(area) ? area : [area as Rect];
      return areas.map(({ x, y, width: w, height: h }, part) => {
        const rect = [x, y, w, h];
        const buffer = program.buffer();
        buffer.uniform('layer_size', width, height);
        buffer.uniform('layer_area', ...rect);
        for (const atlas of atlases.values()) {
          buffer.uniform(atlas.name + '_grid', ...atlas.grid);
          buffer.uniform(atlas.name + '_count', atlas.count);
          buffer.uniformArray(atlas.name + '_pictures', 4, atlas.pictures);
        }
        const taskbarOutlines = state().taskbar.filter(part => part.output === screen.id);
        const bars = throughBar ? taskbarOutlines
          .filter(bar => x < bar.x + bar.width && x + w > bar.x && y < bar.y + bar.height && y + h > bar.y)
          .map(bar => [bar.x, bar.y, bar.width, bar.height]) : undefined;
        return { index, primary, width, height, windows, bars, taskbar: taskbarOutlines[0] ?? null, taskbarOutlines, part, rect, ...buffer };
      });
    });
  }
  let displays: ReturnType<typeof reshape> = [];
  const draw = context.scope.guard((time: number) => {
    const elapsed = previous === undefined ? 0 : Math.min(0.1, time - previous);
    previous = time;
    started ??= time;
    options.frame({ time: (time - started) % 3600, elapsed, displays });
    if (!active) return;
    const pictures = names.map(name => atlases.get(name)?.id);
    const crop = throughBar ? program.offset('roof_bar') : undefined;
    const parts = displays.map(({ index, rect, data, bars }) => ({ display: index, atlases: pictures, above, rect, data, bars, crop, watch: true }));
    send({ layers: [[id, parts]] });
  });
  let animation = motionEnabled();
  const movement = watchDconf(() => {
    const next = motionEnabled();
    if (next === animation) return;
    animation = next;
    syncLayer();
  });
  const visible = observe(context, ['active', 'saving', 'wallpaperVisible'], s => [s.active, s.saving, above || s.wallpaperVisible])(() => syncLayer());
  const drawingChanged = options.drawingChanged && context.scope.guard(options.drawingChanged);
  function syncLayer() {
    const wasDrawing = frames.delete(draw);
    if (slow || !active || !displays.length || !animation || state().saving || !state().active || (!above && !state().wallpaperVisible)) {
      previous = undefined;
      send({ layers: [[id, []]] });
    } else if (compiled) {
      animate(draw);
    } else if (!requested) {
      requested = true;
      send({ program: [id, program.source] });
    }
    const drawing = frames.has(draw);
    if (wasDrawing !== drawing) drawingChanged?.(drawing);
  }
  const resize = context.scope.guard(() => {
    if (active) { displays = reshape(); syncLayer(); }
  });
  programs.set(id, {
    owner: context.manifest.id,
    compiled: context.scope.guard(error => {
      if (error) throw new Error(error);
      compiled = true;
      syncLayer();
    }),
    reconnect() { compiled = requested = false; syncLayer(); },
  });
  changes.add(resize);
  const notices = notifications(context);
  slowPrograms.set(id, context.scope.guard(() => {
    slow = true;
    syncLayer();
    const [title, body] = sync<[string, string]>('effectOff', [context.name, context.name, true]);
    notices.send({ title, body });
  }));
  const layer: Layer = {
    ...context.scope.disposable(() => {
      active = false;
      if (frames.delete(draw)) drawingChanged?.(false);
      changes.delete(resize);
      programs.delete(id);
      slowPrograms.delete(id);
      visible.dispose();
      movement();
      for (const name of atlases.keys()) forget(name);
      if (requested) send({ unload: [id] });
    }),
    get active() { return active; },
    set active(value) {
      if (value === active) return;
      active = value;
      displays = value ? reshape() : [];
      syncLayer();
    },
    reshape: resize,
    setPictures(name, paths) {
      if (!names.includes(name)) throw new Error('Unknown atlas ' + name);
      forget(name);
      if (!paths.length) { resize(); return 0; }
      const id = ++next;
      const files = paths.map(path => confinedPath(reachableFolders(context), path));
      const atlas = { ...sync<Omit<Atlas, 'id' | 'name'>>('atlas', [id, files]), name, id };
      atlases.set(name, atlas);
      sheets.set(id, atlas.file);
      send({ sheets: [[id, atlas.file]] });
      resize();
      return atlas.count;
    },
  };
  layer.active = options.active ?? true;
  return layer;
}

export function graphicsProgram(context: ApiContext, source: string, ready: (error?: string) => void, slow: () => void, warp?: 'Screen' | { Desktop: [number, number][] }) {
  const id = ++next;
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
