import type { AudioLevels, AudioReading, InputSoundFiles, InputSounds, LockedSounds, Sounds } from '@luft/extension-api';
import { confinedPath, reachableFolders } from '../../api/v1/core/confined.ts';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { command, endStream, request, stream } from '../../platform/native.ts';
import { observe, state, watch } from '../state.ts';

const unit = (value: number) => Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0;
const ms = (value = 0) => Math.round(Math.max(0, Math.min(60000, value)));
const keepers = new Set<ApiContext>();

export function lockedSounds(context: ApiContext): LockedSounds {
  return { keep() {
    keepers.add(context);
    return context.scope.disposable(() => { keepers.delete(context); });
  } };
}

export function sounds(context: ApiContext): Sounds {
  let volume = 1;
  const playing = new Set<(fade: number) => void>();
  const active = () => state().active || keepers.has(context);
  const { scope } = context;
  let previous = active();
  scope.disposable(watch(['active'], () => {
    if (active() === previous) return;
    previous = active();
    playing.forEach(update => update(100));
  }));
  return {
    get volume() { return volume; },
    set volume(value) { volume = unit(value); playing.forEach(update => update(40)); },
    play(source, options = {}) {
      const path = confinedPath(reachableFolders(context), source);
      let gain = unit(options.volume ?? 1);
      let stopping = false;
      const listeners = new Set<() => void>();
      const level = () => active() ? gain * volume : 0;
      const paused = () => !!options.loop && !active();
      const update = (fade: number) => command('volume', id, { level: stopping ? 0 : level(), fade: ms(fade), stop: stopping, paused: paused() });
      const id = stream('play', { path, name: context.name, level: level(), fade: ms(options.fadeIn), repeat: !!options.loop, paused: paused() }, error => {
        endStream(id);
        command('ended', id);
        if (error) console.warn(error);
        playing.delete(update);
        handle.dispose();
        listeners.forEach(callback => callback());
        listeners.clear();
      });
      playing.add(update);
      const stop = (fade = 0) => {
        if (!playing.delete(update)) return;
        stopping = true;
        update(fade);
      };
      const handle = scope.disposable(() => stop());
      return {
        ...handle,
        get playing() { return playing.has(update); },
        setVolume(value, fade = 0) { gain = unit(value); if (playing.has(update)) update(fade); },
        stop,
        onEnded(callback) {
          const guarded = scope.guard(callback);
          listeners.add(guarded);
          return scope.disposable(() => { listeners.delete(guarded); });
        },
      };
    },
  };
}

let generation = 0;
export function inputSounds(context: ApiContext): InputSounds {
  const preview = sounds(context);
  let bank: InputSoundFiles = {};
  let keys = 0;
  let clicks = 0;
  let own = 0;
  const announce = () => command('emit', 0, { signal: 'InputSamplesChanged' });
  function levels(clear = false) {
    if (!own || generation !== own) return;
    command('levels', 0, [own, keys, clicks, clear]);
    announce();
  }
  context.scope.disposable(() => {
    if (!own || generation !== own) return;
    own = ++generation;
    levels(true);
  });
  return {
    async load(files) {
      const paths = Object.fromEntries(Object.entries(files).map(([kind, names]) =>
        [kind, names.map(file => confinedPath(reachableFolders(context), file))]));
      const token = own = ++generation;
      command('levels', 0, [token, keys, clicks, false]);
      const problem = await request<string | null>('samples', [token, paths]);
      if (!problem && generation === token) { bank = files; announce(); }
      return problem;
    },
    get keys() { return keys; },
    set keys(value) { keys = unit(value); levels(); },
    get clicks() { return clicks; },
    set clicks(value) { clicks = unit(value); levels(); },
    preview(kind, level) {
      const clips = bank[kind] ?? bank.key;
      if (clips?.length) preview.play(clips[Math.floor(Math.random() * clips.length)]!, { volume: level });
    },
  };
}

function outputMonitor() {
  return state().active ? state().audio?.monitor : null;
}

export function audioLevels(context: ApiContext): AudioLevels {
  return {
    get playing() { return !!outputMonitor(); },
    onPlayingChanged: observe(context, ['active', 'audio'], () => !!outputMonitor()),
    listen(bands) {
      if (!Number.isInteger(bands) || bands < 1 || bands > 64) throw new Error('Expected 1 to 64 bands');
      let id = 0;
      let reading: AudioReading = { level: 0, bands: Array(bands).fill(0) };
      const stop = () => {
        if (!id) return;
        endStream(id);
        command('silence', id);
        id = 0;
        reading = { level: 0, bands: Array(bands).fill(0) };
      };
      const start = () => {
        stop();
        const monitor = outputMonitor();
        if (monitor) id = stream('spectrum', [monitor, bands], value => { reading = value as AudioReading; });
      };
      const changed = observe(context, ['active', 'audio'], outputMonitor)(start);
      start();
      return { ...context.scope.disposable(() => { stop(); changed.dispose(); }), read: () => reading };
    },
  };
}
