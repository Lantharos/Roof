import type {
  AppLines, DesktopFilterOptions, EffectWindow, FilterPass, ScreenEffects, ScreenEffectOptions, ScreenEffectProblem,
  ShaderSource, SurfaceOverlayOptions, WindowEffectHandle, WindowEffectOptions, WindowOverlayOptions, WindowTransitionOptions,
} from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { readKeys, watchDconf, writeKey } from '../../platform/dconf.ts';
import { sync } from '../../platform/native.ts';
import { label } from '../accelerators.ts';
import { register, state } from '../state.ts';
import { graphicUpdates, graphicsProgram } from '../visuals.ts';
import { shader } from './shader.ts';

const overlay = `
uniform vec2 outline_size;
uniform vec4 outline_radii;
uniform float outline_scale;
uniform float outline_time;
uniform float outline_margin;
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
layout(set=0,binding=2) uniform texture2D roof_previous;
#define filter_read(input_texture, coordinate) texture(sampler2D(roof_previous, roof_sampler), coordinate)
uniform vec2 filter_size;
uniform float filter_scale;
uniform float filter_time;
uniform float filter_play;
vec4 filter_scene(vec2 position) { return roof_sample(position); }
`;

function prepare({ kind, declarations, shader: body }: ShaderSource) {
  const common = kind === 'overlay' ? overlay : kind === 'window' ? windowShader : filter;
  const start = kind === 'overlay'
    ? 'vec2 outline_position = roof_uv * (outline_size + 2.0 * outline_margin) - outline_margin; vec4 outline_color = vec4(0.0);'
    : kind === 'window' ? 'vec2 window_uv = roof_uv; vec4 window_color = window_sample(window_uv);'
    : 'vec2 filter_uv = roof_uv; vec4 filter_color = filter_scene(filter_uv);';
  const color = kind === 'overlay' ? 'outline_color' : kind + '_color';
  return shader(common + (declarations ?? ''), start + '\n{\n' + body + '\n}\nroof_out = ' + color + ';');
}

const key = '/com/lantharos/kestrel/screen-effects-off';
const linesKey = '/com/lantharos/kestrel/app-lines';
const shortcutKey = '/com/lantharos/kestrel/keybindings/screen-effects-off';

export function effects(context: ApiContext): ScreenEffects {
  const { scope } = context;
  const readOff = () => readKeys([key])[key] === true;
  let off = readOff();
  let lines: AppLines = 'none';
  const keys = (readKeys([shortcutKey])[shortcutKey] ?? ['<Control><Alt>Escape']) as string[];
  const listeners = new Set<() => void>();
  const writeLines = () => void writeKey(linesKey, off ? 'none' : lines);
  register(context, 'shortcut', () => ({ keys }), () => void writeKey(key, true));
  scope.disposable(watchDconf(() => {
    const value = readOff();
    if (value === off) return;
    off = value;
    writeLines();
    for (const changed of listeners) changed();
  }));
  scope.disposable(() => { if (lines !== 'none') void writeKey(linesKey, 'none'); });

  function attach(source: ShaderSource, options: WindowEffectOptions | SurfaceOverlayOptions | DesktopFilterOptions, margin = 0) {
    const material = prepare(source);
    let problem: ScreenEffectProblem | null = null;
    let ready = false;
    let play = 0;
    let until = 0;
    let previous = -Infinity;
    const values = new Map<string, number[]>();
    const updates = graphicUpdates(scope.guard(paint));
    const intermediate = 'passes' in options ? options.passes.slice(0, -1) : [];
    const pending = new Set<number>();
    function compile(material: ReturnType<typeof prepare>, index: number) {
      pending.add(index);
      return graphicsProgram(context, material.source, error => {
      if (error) {
        problem = 'shader';
        options.onProblem?.(problem, error);
        console.warn(options.label + ' shader failed: ' + error);
      } else {
        pending.delete(index);
        ready = !pending.size;
        updates.repaintOnce();
      }
      });
    }
    const stages = intermediate.map((pass, index) => {
      const stage = prepare({ ...pass, kind: 'filter' });
      return { stage, divisor: Math.round(1 / (pass.scale ?? 1)), handle: compile(stage, index) };
    });
    const program = compile(material, -1);
    const started = new Map<string, number>();
    function paint(time: number) {
      if (!ready || off) {
        updates.pause();
        if (ready) program.draw([]);
        return;
      }
      if (play) { until = time + play; play = 0; }
      if (typeof options.animated === 'number' && time - previous < 1 / options.animated) return;
      previous = time;
      const parts: object[] = [];
      let animate = false;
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
          uniform('filter_play', Math.max(0, until - time));
          const passes = stages.map(({ stage, divisor, handle }) => {
            const buffer = make(stage);
            buffer.uniform('filter_size', width, height);
            buffer.uniform('filter_scale', scale);
            buffer.uniform('filter_time', time);
            return { id: handle.id, divisor, data: buffer.data };
          });
          parts.push({ display, data, passes, captured: options.captured, above: options.scope !== 'desktop', rect: [0, 0, width, height], backdrop: Math.ceil((options.reach ?? 0) * scale) });
          continue;
        }
        const subjects = 'match' in options ? screen.windows : screen.taskbar.filter(() => options.surfaces.includes('taskbar'));
        for (const subject of subjects) {
          const { id, x, y, width: w, height: h, radii } = subject;
          const target = 'match' in options ? id : undefined;
          if ('match' in options && !options.match((subject as typeof subject & { info: EffectWindow }).info)) continue;
          const { data, uniform } = make();
          if (source.kind === 'window') {
            uniform('window_size', w, h);
            uniform('window_frame', 0, 0, 1, 1);
            uniform('window_time', time);
            uniform('window_app_color', -1, -1, -1);
            let progress = 1;
            if ('kinds' in options) {
              const transition = options as WindowTransitionOptions;
              if (!transition.kinds.includes('open')) continue;
              if (!started.has(id)) started.set(id, time);
              progress = (time - started.get(id)!) * 1000 / transition.duration;
              if (progress >= 1) continue;
              animate = true;
            }
            uniform('window_progress', progress);
          } else {
            uniform('outline_size', w, h);
            uniform('outline_radii', ...radii);
            uniform('outline_scale', scale);
            uniform('outline_time', time);
            uniform('outline_margin', margin);
            uniform('outline_app_color', -1, -1, -1);
          }
          parts.push({ display, target, data, above: true, replace: source.kind === 'window', rect: [x - margin, y - margin, w + margin * 2, h + margin * 2] });
        }
      }
      program.draw(parts);
      if (!animate && !(parts.length && (options.animated || until > time))) updates.pause();
    }
    listeners.add(updates.repaintOnce);
    return {
      ...scope.disposable(() => {
        listeners.delete(updates.repaintOnce);
        updates.dispose();
        program.dispose();
        for (const stage of stages) stage.handle.dispose();
      }),
      get problem() { return problem; },
      play(ms: number) { play = ms / 1000; updates.repaintOnce(); },
      set(name: string, ...components: number[]) { values.set(name, components); updates.repaintOnce(); },
      refresh: updates.repaintOnce,
    };
  }

  function windowEffect(options: WindowOverlayOptions, kind: ShaderSource['kind']): WindowEffectHandle {
    return attach({ ...options, kind }, options, options.margin);
  }

  return {
    get off() { return off; },
    shortcut: keys[0] ? label(keys[0]) : null,
    onOffChanged(callback) {
      const change = scope.guard(callback);
      listeners.add(change);
      return scope.disposable(() => listeners.delete(change));
    },
    turnBackOn() { return writeKey(key, false); },
    apps: () => state().apps,
    check: source => sync('checkShader', prepare(source).source),
    addWindowOverlay: options => windowEffect(options, 'overlay'),
    addWindowShader: options => windowEffect(options, 'window'),
    addWindowTransition: options => windowEffect(options, 'window'),
    addSurfaceOverlay: options => attach({ ...options, kind: 'overlay' }, options),
    addDesktopFilter(options) {
      function build(passes: readonly FilterPass[]) {
        return attach({ ...passes[passes.length - 1], kind: 'filter' }, Object.assign(options, { passes }));
      }
      let active = build(options.passes);
      return {
        get problem() { return active.problem; },
        set: (name, ...values) => active.set(name, ...values),
        play: ms => active.play(ms),
        setCaptured(value) { options.captured = value; active.refresh(); },
        setPasses(passes) { active.dispose(); active = build(passes); },
        dispose: () => active.dispose(),
      };
    },
    setAppLines(value) { lines = value; writeLines(); },
  };
}
