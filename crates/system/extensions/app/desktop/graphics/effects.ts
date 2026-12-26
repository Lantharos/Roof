import type {
  AppLines, DesktopFilterOptions, EffectWindow, FilterPass, ScreenEffects, ScreenEffectProblem,
  ShaderSource, SurfaceOverlayOptions, WindowEffectHandle, WindowEffectOptions, WindowOverlayOptions, WindowTransitionOptions,
} from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { readKeys, watchDconf, writeKey } from '../../platform/dconf.ts';
import { sync } from '../../platform/native.ts';
import { label } from '../controls/accelerators.ts';
import { observe, register, state } from '../state.ts';
import { notifications } from '../services/notices.ts';
import { motionEnabled } from '../appearance.ts';
import { appColor } from './colors.ts';
import { panelsOn } from './panels.ts';
import { graphicUpdates, graphicsProgram } from '../visuals/programs.ts';
import { samplers, shader } from './shader.ts';
import { offKey, stayOff, wasInterrupted } from './trial.ts';

const overlay = `
uniform vec2 outline_size;
uniform vec4 outline_radii;
uniform float outline_scale;
uniform float outline_time;
uniform vec4 outline_area;
uniform vec3 outline_app_color;
float outline_distance(vec2 point) {
  return outline_distance(point, vec4(0.,0.,outline_size), outline_radii);
}
float outline_corner_reach(float r) { return outline_corner_reach(vec4(0.,0.,outline_size), r); }
float outline_inside(vec2 point) { return clamp(0.5 - outline_distance(point) * outline_scale, 0., 1.); }
`;
const texture = `
layout(set=0,binding=0) uniform texture2D roof_input;
layout(set=0,binding=1) uniform sampler roof_sampler;
vec4 roof_sample(vec2 uv) { return texture(sampler2D(roof_input, roof_sampler), uv); }
`;
const windowShader = texture + `
uniform vec2 window_size;
uniform vec4 window_frame;
uniform float window_time;
uniform float window_progress;
uniform vec3 window_app_color;
vec4 window_sample(vec2 position) { return roof_sample(position); }
float window_inside(vec2 position) {
  vec2 edges = step(window_frame.xy, position) * step(position, window_frame.xy + window_frame.zw);
  return edges.x * edges.y;
}
`;
const filter = texture + `
#define filter_read(input_texture, coordinate) texture(input_texture, coordinate)
uniform vec2 filter_size;
uniform float filter_scale;
uniform float filter_time;
uniform float filter_play;
uniform vec4 filter_crop;
uniform vec4 filter_source;
vec4 filter_scene(vec2 position) {
  if (filter_crop.z == 0.) return roof_sample(position);
  vec2 uv = (position - filter_crop.xy) / filter_crop.zw;
  if (min(uv.x, uv.y) < 0. || max(uv.x, uv.y) > 1.) return vec4(0.);
  return roof_sample(filter_source.xy + uv * filter_source.zw);
}
`;

function prepare({ kind, declarations, shader: body }: ShaderSource, stages = 8) {
  const common = kind === 'overlay' ? overlay : kind === 'window' ? windowShader : filter + samplers(Array.from({ length: stages }, (_, i) => 'cogl_sampler' + (i + 1)));
  const start = kind === 'overlay'
    ? 'vec2 outline_position = outline_area.xy + roof_uv * outline_area.zw; vec4 outline_color = vec4(0.0);'
    : kind === 'window' ? 'vec2 window_uv = roof_uv; vec4 window_color = window_sample(window_uv);'
    : 'vec2 filter_uv = roof_uv; vec4 filter_color = filter_scene(filter_uv);';
  const color = kind === 'filter' ? 'filter_crop.z == 0. ? vec4(filter_color.rgb, 1.0) : vec4(filter_color.rgb * filter_color.a, filter_color.a)' : kind === 'overlay' ? 'outline_color' : 'window_color';
  return shader(common + (declarations ?? ''), start + '\n{\n' + body + '\n}\nroof_out = ' + color + ';');
}

function cursorWarp({ scope, warps, shownAt }: DesktopFilterOptions) {
  if (scope !== 'desktop') return warps ? 'Screen' as const : undefined;
  if (!shownAt) return;
  const steps = 64;
  const position = (v: number) => Math.round(Math.max(0, Math.min(1, v)) * 65535);
  const grid: [number, number][] = [];
  for (let y = 0; y <= steps; y++) {
    for (let x = 0; x <= steps; x++) {
      const [u, v] = shownAt(x / steps, y / steps);
      if (!Number.isFinite(u) || !Number.isFinite(v)) throw new Error('Invalid cursor position');
      grid.push([position(u), position(v)]);
    }
  }
  return { Desktop: grid };
}

const linesKey = '/com/lantharos/luft/app-lines';
const shortcutKey = '/com/lantharos/luft/keybindings/screen-effects-off';

const filters: (() => void)[] = [];
let stayingOff = false;

export function effects(context: ApiContext): ScreenEffects {
  const { scope } = context;
  const readOff = () => wasInterrupted() || readKeys([offKey])[offKey] === true;
  let motion = motionEnabled();
  let off = readOff();
  const notices = notifications(context);
  const turnBackOn = () => void writeKey(offKey, false);
  let lines: AppLines = 'none';
  const readShortcut = () => (readKeys([shortcutKey])[shortcutKey] ?? ['<Control><Alt>Escape']) as string[];
  let keys = readShortcut();
  const listeners = new Set<() => void>();
  const writeLines = () => void writeKey(linesKey, off ? 'none' : lines);
  function tellOff() {
    const [title, body, label] = sync<[string, string, string]>('effectsOff');
    notices.send({ title, body, urgent: true, actions: [{ label, onActivate: turnBackOn }] });
  }
  if (wasInterrupted() && !stayingOff) {
    stayingOff = true;
    tellOff();
    void stayOff();
  }
  const holdShortcut = () => register(context, 'shortcut', () => ({ keys }), () => void writeKey(offKey, true));
  let shortcut = holdShortcut();
  scope.disposable(watchDconf(() => {
    const bound = readShortcut();
    if (bound.join() !== keys.join()) {
      keys = bound;
      shortcut.dispose();
      shortcut = holdShortcut();
    }
    const value = readOff();
    const enabled = motionEnabled();
    if (value === off && enabled === motion) return;
    motion = enabled;
    if (off !== value) {
      off = value;
      writeLines();
      if (off) tellOff();
    }
    for (const changed of listeners) changed();
  }));
  scope.disposable(() => { if (lines !== 'none') void writeKey(linesKey, 'none'); });

  function attach(source: ShaderSource, options: WindowEffectOptions | SurfaceOverlayOptions | DesktopFilterOptions, margin = 0) {
    let problem: ScreenEffectProblem | null = null;
    let play = 0;
    let started = 0;
    let duration = 0;
    const color = ((source.declarations ?? '') + source.shader).includes('_app_color');
    const pace = typeof options.animated === 'number' ? options.animated : 30;
    let previous = -Infinity;
    const values = new Map<string, number[]>();
    const updates = graphicUpdates(scope.guard(paint));
    if ('passes' in options) {
      filters.at(-1)?.();
      filters.push(updates.repaintOnce);
    }
    const view = observe(context, ['active', 'saving', 'panels'], s => [s.active, s.saving, 'surfaces' in options ? s.panels : null])(updates.repaintOnce);
    const resting = () => !motion || updates.resting || state().saving;
    function stop(reason: ScreenEffectProblem, detail: string) {
      if (problem) return;
      problem = reason;
      unstack();
      updates.pause();
      current?.dispose();
      pending?.dispose();
      current = pending = undefined;
      const [title, body] = sync<[string, string]>('effectOff', [options.label, context.name, reason === 'slow']);
      notices.send({ title, body });
      options.onProblem?.(reason, detail);
    }
    function unstack() {
      const at = filters.indexOf(updates.repaintOnce);
      if (at < 0) return;
      filters.splice(at, 1);
      filters.at(-1)?.();
    }
    function compile(source: ShaderSource, passes?: readonly FilterPass[]) {
      if (passes && (!passes.length || passes.length > 9)) throw new Error('Invalid number of filter passes');
      const warp = 'passes' in options ? cursorWarp(options) : undefined;
      const intermediate = passes?.slice(0, -1) ?? [];
      const material = prepare(source, intermediate.length);
      const waiting = new Set<number>();
      function load(stage: ReturnType<typeof prepare>, index: number) {
        waiting.add(index);
        return graphicsProgram(context, stage.source, error => {
          if (error) {
            console.warn(options.label + ' shader failed: ' + error);
            stop('shader', error);
            return;
          }
          waiting.delete(index);
          if (!waiting.size) updates.repaintOnce();
        }, () => stop('slow', ''), index === -1 ? warp : undefined);
      }
      const stages = intermediate.map((pass, index) => {
        const stage = prepare({ ...pass, kind: 'filter' }, index);
        return { stage, divisor: Math.round(1 / (pass.scale ?? 1)), handle: load(stage, index) };
      });
      const program = load(material, -1);
      return {
        material, stages, program,
        get ready() { return !waiting.size; },
        dispose() { program.dispose(); for (const stage of stages) stage.handle.dispose(); },
      };
    }

    let current: ReturnType<typeof compile> | undefined;
    let pending: ReturnType<typeof compile> | undefined = compile(source, 'passes' in options ? options.passes : undefined);

    function paint(time: number) {
      const group = pending?.ready ? pending : current;
      if (!group || off || !state().active || ('passes' in options && filters.at(-1) !== updates.repaintOnce)) {
        updates.pause();
        current?.program.draw([]);
        return;
      }
      const { material, program, stages } = group;
      if (play) { duration = play; started = time; play = 0; }
      const moving = !resting();
      if (!moving || time >= started + duration) duration = 0;
      if (group === current && moving && (options.animated || duration) && time - previous + 0.0005 < 1 / pace) return previous + 1 / pace;
      previous = time;
      const progress = duration ? (time - started) / duration : 0;
      const parts: object[] = [];
      for (const screen of updates.screens) {
        if (screen.fullscreen && !options.fullscreen) continue;
        const { width, height, scale, index: display } = screen;
        const make = (source = material) => {
          const buffer = source.buffer();
          for (const [name, components] of values) buffer.uniform(name, ...components);
          return buffer;
        };
        if ('passes' in options) {
          const { data, uniform } = make();
          uniform('filter_size', width, height);
          uniform('filter_scale', scale);
          uniform('filter_time', time);
          uniform('filter_play', progress);
          const passes = stages.map(({ stage, divisor, handle }) => {
            const buffer = make(stage);
            buffer.uniform('filter_size', width, height);
            buffer.uniform('filter_scale', scale);
            buffer.uniform('filter_time', time);
            buffer.uniform('filter_play', progress);
            return { id: handle.id, divisor, data: buffer.data };
          });
          const bars = options.scope === 'desktop' ? screen.taskbar.map(({ x, y, width, height }) => [x, y, width, height]) : [];
          parts.push({ display, data, passes, bars, crop: material.offset('filter_crop'), watch: true, captured: options.captured, above: options.scope !== 'desktop', rect: [0, 0, width, height], backdrop: Math.ceil(Math.max(width, height) * Math.min(1, Math.max(0, options.reach ?? 0)) * scale) });
          continue;
        }
        const subjects = 'match' in options ? screen.windows : panelsOn(screen, options.surfaces);
        for (const subject of subjects) {
          const { id, x, y, width: w, height: h, radii } = subject;
          const target = 'match' in options ? id : undefined;
          const window = (subject as typeof subject & { info: EffectWindow }).info;
          if ('match' in options && !options.match(window)) continue;
          const tint = color && window ? appColor(window, updates.repaintOnce) : [-1, -1, -1];
          const { data, uniform } = make();
          let transition;
          if (source.kind === 'window') {
            uniform('window_size', w, h);
            uniform('window_frame', 0, 0, 1, 1);
            uniform('window_time', time);
            uniform('window_app_color', ...tint);
            if ('kinds' in options) {
              if (!motion) continue;
              const { kinds, duration } = options as WindowTransitionOptions;
              transition = { open: kinds.includes('open'), close: kinds.includes('close'), duration, progress: material.offset('window_progress') };
            }
            uniform('window_progress', 1);
          } else {
            uniform('outline_size', w, h);
            uniform('outline_radii', ...radii);
            uniform('outline_scale', scale);
            uniform('outline_time', time);

            uniform('outline_app_color', ...tint);
          }
          const width = w + 2 * margin, height = h + 2 * margin;
          const band = 'inset' in options && typeof options.inset === 'number' ? Math.ceil(margin + options.inset + 5) : 0;
          const areas = band > 0 && Math.min(width, height) > 2 * band ? [
            [0, 0, width, band], [0, height - band, width, band],
            [0, band, band, height - 2 * band], [width - band, band, band, height - 2 * band],
          ] : [[0, 0, width, height]];
          for (const [dx, dy, sw, sh] of areas) {
            uniform('outline_area', dx - margin, dy - margin, sw, sh);
            parts.push({ display, target, data: areas.length > 1 ? data.slice() : data, transition, watch: true, above: true,
              frame: source.kind === 'window' ? material.offset('window_frame') : undefined,
              rect: [x - margin + dx, y - margin + dy, sw, sh] });
          }
        }
      }
      if (group === pending) {
        program.draw(parts, current?.program.id);
        current?.dispose();
        current = pending;
        pending = undefined;
      } else program.draw(parts);
      if (!moving || !parts.length || !(options.animated || duration)) updates.pause();
      return time + 1 / pace;
    }
    listeners.add(updates.repaintOnce);
    return {
      ...scope.disposable(() => {
        listeners.delete(updates.repaintOnce);
        view.dispose();
        unstack();
        updates.dispose();
        current?.dispose();
        pending?.dispose();
      }),
      get problem() { return problem; },
      play(ms: number) { if (!resting()) { play = ms / 1000; updates.repaintOnce(); } },
      set(name: string, ...components: number[]) { values.set(name, components); updates.repaintOnce(); },
      refresh: updates.repaintOnce,
      setCaptured(value: boolean) {
        if ('passes' in options) { options.captured = value; updates.repaintOnce(); }
      },
      setReach(value: number) {
        if ('passes' in options && options.reach !== value) { options.reach = value; updates.repaintOnce(); }
      },
      setPasses(passes: readonly FilterPass[]) {
        if (problem) return;
        const next = compile({ ...passes[passes.length - 1], kind: 'filter' }, passes);
        pending?.dispose();
        pending = next;
      },
    };
  }

  function windowEffect(options: WindowOverlayOptions, kind: ShaderSource['kind']): WindowEffectHandle {
    return attach({ ...options, kind }, options, options.margin);
  }

  return {
    get off() { return off; },
    get shortcut() { return keys[0] ? label(keys[0]) : null; },
    onOffChanged(callback) {
      const change = scope.guard(callback);
      listeners.add(change);
      return scope.disposable(() => listeners.delete(change));
    },
    turnBackOn,
    apps: () => state().apps.map(({ id, name }) => ({ id, name })),
    check: source => sync('checkShader', prepare(source).source),
    addWindowOverlay: options => windowEffect(options, 'overlay'),
    addWindowShader: options => windowEffect(options, 'window'),
    addWindowTransition: options => windowEffect(options, 'window'),
    addSurfaceOverlay: options => attach({ ...options, kind: 'overlay' }, options),
    addDesktopFilter(options) {
      const passes = options.passes;
      return attach({ ...passes[passes.length - 1], kind: 'filter' }, { ...options });
    },
    setAppLines(value) { lines = value; writeLines(); },
  };
}
