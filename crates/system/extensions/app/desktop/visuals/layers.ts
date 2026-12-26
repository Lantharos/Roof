import type { Layer, LayerOptions, Rect } from '@luft/extension-api';
import { confinedPath, reachableFolders } from '../../api/v1/core/confined.ts';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { watchDconf } from '../../platform/dconf.ts';
import { command, sync } from '../../platform/native.ts';
import { motionEnabled } from '../appearance.ts';
import { samplers, shader } from '../graphics/shader.ts';
import { notifications } from '../services/notices.ts';
import { observe, state } from '../state.ts';
import { animate, frames } from './frames.ts';
import { programs, slowPrograms } from './programs.ts';
import { nextId, send, sheets } from './renderer.ts';
import { changes, screens } from './screens.ts';

export function addLayer(context: ApiContext, options: LayerOptions): Layer {
  const id = nextId();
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
      const id = nextId();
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
